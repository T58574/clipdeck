use rusqlite::{params, Connection, Result as SqlResult};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::domain::errors::DownloadError;
use crate::domain::models::{
    AppSettings, DownloadJob, DownloadProgress, JobLifecycleStatus, LibraryItem, LogEntry, Preset,
};
use crate::format_resolver::get_default_presets;

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(db_path: Option<&Path>) -> Result<Self, String> {
        let path = if let Some(p) = db_path {
            p.to_path_buf()
        } else {
            let app_data = dirs::data_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("0xYTDownload");
            std::fs::create_dir_all(&app_data).map_err(|e| e.to_string())?;
            app_data.join("ytdownload.db")
        };

        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.run_migrations().map_err(|e| e.to_string())?;
        db.recover_crashed_jobs().map_err(|e| e.to_string())?;
        db.seed_defaults().map_err(|e| e.to_string())?;
        Ok(db)
    }

    pub fn in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.run_migrations().map_err(|e| e.to_string())?;
        db.seed_defaults().map_err(|e| e.to_string())?;
        Ok(db)
    }

    fn run_migrations(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS downloads (
                id TEXT PRIMARY KEY,
                correlation_id TEXT NOT NULL,
                url TEXT NOT NULL,
                title TEXT NOT NULL,
                thumbnail TEXT,
                uploader TEXT,
                duration_secs INTEGER,
                selected_format_id TEXT NOT NULL,
                selected_video_format_id TEXT,
                selected_audio_format_id TEXT,
                container TEXT NOT NULL,
                resolution_label TEXT NOT NULL,
                download_dir TEXT NOT NULL,
                output_filename TEXT NOT NULL,
                final_path TEXT,
                status TEXT NOT NULL,
                progress_json TEXT NOT NULL,
                retry_count INTEGER NOT NULL DEFAULT 0,
                max_retries INTEGER NOT NULL DEFAULT 3,
                priority INTEGER NOT NULL DEFAULT 0,
                error_json TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                completed_at TEXT
            );

            CREATE TABLE IF NOT EXISTS library (
                id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                title TEXT NOT NULL,
                uploader TEXT,
                source_url TEXT NOT NULL,
                duration_secs INTEGER,
                format_note TEXT,
                container TEXT NOT NULL,
                resolution TEXT,
                filesize_bytes INTEGER NOT NULL,
                local_path TEXT NOT NULL,
                thumbnail_path TEXT,
                downloaded_at TEXT NOT NULL,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                tags_json TEXT NOT NULL DEFAULT '[]'
            );

            CREATE TABLE IF NOT EXISTS presets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                preferred_container TEXT NOT NULL,
                preferred_video_codec TEXT,
                preferred_audio_codec TEXT,
                max_resolution TEXT,
                audio_only INTEGER NOT NULL DEFAULT 0,
                extract_audio_format TEXT,
                embed_thumbnail INTEGER NOT NULL DEFAULT 1,
                embed_subtitles INTEGER NOT NULL DEFAULT 0,
                auto_fallback INTEGER NOT NULL DEFAULT 1,
                is_default INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS diagnostic_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                level TEXT NOT NULL,
                correlation_id TEXT,
                message TEXT NOT NULL,
                technical_details TEXT
            );
            "#,
        )?;

        Ok(())
    }

    fn seed_defaults(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();

        // Seed default presets if table is empty
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM presets", [], |r| r.get(0))?;
        if count == 0 {
            for p in get_default_presets() {
                conn.execute(
                    r#"
                    INSERT INTO presets (
                        id, name, description, preferred_container, preferred_video_codec,
                        preferred_audio_codec, max_resolution, audio_only, extract_audio_format,
                        embed_thumbnail, embed_subtitles, auto_fallback, is_default
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                    "#,
                    params![
                        p.id, p.name, p.description, p.preferred_container,
                        p.preferred_video_codec, p.preferred_audio_codec, p.max_resolution,
                        p.audio_only as i32, p.extract_audio_format,
                        p.embed_thumbnail as i32, p.embed_subtitles as i32,
                        p.auto_fallback as i32, p.is_default as i32
                    ],
                )?;
            }
        }

        // Seed default settings if not exists
        let settings_count: i64 = conn.query_row("SELECT COUNT(*) FROM settings", [], |r| r.get(0))?;
        if settings_count == 0 {
            let defaults = AppSettings::default();
            let json = serde_json::to_string(&defaults).unwrap_or_default();
            conn.execute(
                "INSERT INTO settings (key, value) VALUES ('app_settings', ?1)",
                params![json],
            )?;
        }

        Ok(())
    }

    /// Crash recovery: recovers interrupted jobs on startup
    fn recover_crashed_jobs(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"
            UPDATE downloads 
            SET status = 'QUEUED', 
                progress_json = '{"stage":"QUEUED","percent":0.0,"downloadedBytes":0,"totalBytes":0,"speedBytesPerSec":0,"etaSeconds":0,"currentStream":"recovered","message":"Recovered after application restart"}'
            WHERE status IN ('DOWNLOADING', 'PROCESSING', 'VERIFYING', 'ANALYZING')
            "#,
            [],
        )?;
        Ok(())
    }

    // Job persistence
    pub fn save_job(&self, job: &DownloadJob) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        let progress_json = serde_json::to_string(&job.progress).unwrap_or_default();
        let error_json = job.error.as_ref().map(|e| serde_json::to_string(e).unwrap_or_default());
        let status_str = format!("{:?}", job.status).to_uppercase();

        conn.execute(
            r#"
            INSERT INTO downloads (
                id, correlation_id, url, title, thumbnail, uploader, duration_secs,
                selected_format_id, selected_video_format_id, selected_audio_format_id,
                container, resolution_label, download_dir, output_filename, final_path,
                status, progress_json, retry_count, max_retries, priority, error_json,
                created_at, updated_at, completed_at
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24
            )
            ON CONFLICT(id) DO UPDATE SET
                status = excluded.status,
                progress_json = excluded.progress_json,
                retry_count = excluded.retry_count,
                final_path = excluded.final_path,
                error_json = excluded.error_json,
                updated_at = excluded.updated_at,
                completed_at = excluded.completed_at
            "#,
            params![
                job.id, job.correlation_id, job.url, job.title, job.thumbnail, job.uploader,
                job.duration_secs, job.selected_format_id, job.selected_video_format_id,
                job.selected_audio_format_id, job.container, job.resolution_label, job.download_dir,
                job.output_filename, job.final_path, status_str, progress_json, job.retry_count,
                job.max_retries, job.priority, error_json, job.created_at, job.updated_at, job.completed_at
            ],
        ).map_err(|e| e.to_string())?;

        Ok(())
    }

    pub fn get_all_jobs(&self) -> Result<Vec<DownloadJob>, String> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, correlation_id, url, title, thumbnail, uploader, duration_secs,
                   selected_format_id, selected_video_format_id, selected_audio_format_id,
                   container, resolution_label, download_dir, output_filename, final_path,
                   status, progress_json, retry_count, max_retries, priority, error_json,
                   created_at, updated_at, completed_at
            FROM downloads
            ORDER BY priority DESC, created_at ASC
            "#,
        ).map_err(|e| e.to_string())?;

        let rows = stmt.query_map([], |row| {
            let status_str: String = row.get(15)?;
            let status = match status_str.to_uppercase().as_str() {
                "QUEUED" => JobLifecycleStatus::Queued,
                "ANALYZING" => JobLifecycleStatus::Analyzing,
                "READY" => JobLifecycleStatus::Ready,
                "DOWNLOADING" => JobLifecycleStatus::Downloading,
                "PROCESSING" => JobLifecycleStatus::Processing,
                "VERIFYING" => JobLifecycleStatus::Verifying,
                "COMPLETED" => JobLifecycleStatus::Completed,
                "FAILED" => JobLifecycleStatus::Failed,
                "CANCELLED" => JobLifecycleStatus::Cancelled,
                "PAUSED" => JobLifecycleStatus::Paused,
                _ => JobLifecycleStatus::Queued,
            };

            let progress_str: String = row.get(16)?;
            let progress: DownloadProgress = serde_json::from_str(&progress_str).unwrap_or_default();

            let error_str: Option<String> = row.get(20)?;
            let error: Option<DownloadError> = error_str.and_then(|s| serde_json::from_str(&s).ok());

            Ok(DownloadJob {
                id: row.get(0)?,
                correlation_id: row.get(1)?,
                url: row.get(2)?,
                title: row.get(3)?,
                thumbnail: row.get(4)?,
                uploader: row.get(5)?,
                duration_secs: row.get(6)?,
                selected_format_id: row.get(7)?,
                selected_video_format_id: row.get(8)?,
                selected_audio_format_id: row.get(9)?,
                container: row.get(10)?,
                resolution_label: row.get(11)?,
                download_dir: row.get(12)?,
                output_filename: row.get(13)?,
                final_path: row.get(14)?,
                status,
                progress,
                retry_count: row.get(17)?,
                max_retries: row.get(18)?,
                priority: row.get(19)?,
                error,
                verification: None,
                created_at: row.get(21)?,
                updated_at: row.get(22)?,
                completed_at: row.get(23)?,
            })
        }).map_err(|e| e.to_string())?;

        let mut jobs = Vec::new();
        for r in rows {
            if let Ok(j) = r {
                jobs.push(j);
            }
        }
        Ok(jobs)
    }

    pub fn delete_job(&self, job_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM downloads WHERE id = ?1", params![job_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn clear_completed_jobs(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM downloads WHERE status IN ('COMPLETED', 'CANCELLED', 'FAILED')", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // Library
    pub fn save_library_item(&self, item: &LibraryItem) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        let tags_json = serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".into());

        conn.execute(
            r#"
            INSERT INTO library (
                id, source_id, title, uploader, source_url, duration_secs, format_note,
                container, resolution, filesize_bytes, local_path, thumbnail_path,
                downloaded_at, is_favorite, tags_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
            ON CONFLICT(id) DO UPDATE SET
                is_favorite = excluded.is_favorite,
                tags_json = excluded.tags_json
            "#,
            params![
                item.id, item.source_id, item.title, item.uploader, item.source_url,
                item.duration_secs, item.format_note, item.container, item.resolution,
                item.filesize_bytes as i64, item.local_path, item.thumbnail_path,
                item.downloaded_at, item.is_favorite as i32, tags_json
            ],
        ).map_err(|e| e.to_string())?;

        Ok(())
    }

    pub fn get_library_items(&self, search: Option<&str>, filter: Option<&str>) -> Result<Vec<LibraryItem>, String> {
        let conn = self.conn.lock().unwrap();
        let mut query = String::from("SELECT id, source_id, title, uploader, source_url, duration_secs, format_note, container, resolution, filesize_bytes, local_path, thumbnail_path, downloaded_at, is_favorite, tags_json FROM library WHERE 1=1");

        let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();

        if let Some(s) = search {
            if !s.trim().is_empty() {
                query.push_str(" AND (title LIKE ? OR uploader LIKE ?)");
                let pattern = format!("%{}%", s.trim());
                params_vec.push(rusqlite::types::Value::Text(pattern.clone()));
                params_vec.push(rusqlite::types::Value::Text(pattern));
            }
        }

        if let Some(f) = filter {
            match f.to_lowercase().as_str() {
                "favorites" => query.push_str(" AND is_favorite = 1"),
                "videos" => query.push_str(" AND container IN ('mp4', 'mkv', 'webm', 'mov', 'avi')"),
                "music" => query.push_str(" AND container IN ('mp3', 'm4a', 'flac', 'wav', 'opus', 'aac')"),
                _ => {}
            }
        }

        query.push_str(" ORDER BY downloaded_at DESC");

        let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params_vec.iter()), |row| {
            let tags_str: String = row.get(14)?;
            let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
            let is_fav_int: i32 = row.get(13)?;

            Ok(LibraryItem {
                id: row.get(0)?,
                source_id: row.get(1)?,
                title: row.get(2)?,
                uploader: row.get(3)?,
                source_url: row.get(4)?,
                duration_secs: row.get(5)?,
                format_note: row.get(6)?,
                container: row.get(7)?,
                resolution: row.get(8)?,
                filesize_bytes: row.get::<_, i64>(9)? as u64,
                local_path: row.get(10)?,
                thumbnail_path: row.get(11)?,
                downloaded_at: row.get(12)?,
                is_favorite: is_fav_int == 1,
                tags,
            })
        }).map_err(|e| e.to_string())?;

        let mut items = Vec::new();
        for r in rows {
            if let Ok(item) = r {
                items.push(item);
            }
        }
        Ok(items)
    }

    pub fn delete_library_item(&self, item_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM library WHERE id = ?1", params![item_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn toggle_library_favorite(&self, item_id: &str) -> Result<bool, String> {
        let conn = self.conn.lock().unwrap();
        let current_fav: i32 = conn.query_row("SELECT is_favorite FROM library WHERE id = ?1", params![item_id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let new_fav = if current_fav == 1 { 0 } else { 1 };
        conn.execute("UPDATE library SET is_favorite = ?1 WHERE id = ?2", params![new_fav, item_id])
            .map_err(|e| e.to_string())?;
        Ok(new_fav == 1)
    }

    pub fn check_duplicate(&self, url: &str, source_id: Option<&str>) -> Result<Option<LibraryItem>, String> {
        let conn = self.conn.lock().unwrap();
        let query = if let Some(sid) = source_id {
            conn.query_row(
                "SELECT id, source_id, title, uploader, source_url, duration_secs, format_note, container, resolution, filesize_bytes, local_path, thumbnail_path, downloaded_at, is_favorite, tags_json FROM library WHERE source_url = ?1 OR source_id = ?2 LIMIT 1",
                params![url, sid],
                |row| {
                    let tags_str: String = row.get(14)?;
                    let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
                    let is_fav_int: i32 = row.get(13)?;

                    Ok(LibraryItem {
                        id: row.get(0)?,
                        source_id: row.get(1)?,
                        title: row.get(2)?,
                        uploader: row.get(3)?,
                        source_url: row.get(4)?,
                        duration_secs: row.get(5)?,
                        format_note: row.get(6)?,
                        container: row.get(7)?,
                        resolution: row.get(8)?,
                        filesize_bytes: row.get::<_, i64>(9)? as u64,
                        local_path: row.get(10)?,
                        thumbnail_path: row.get(11)?,
                        downloaded_at: row.get(12)?,
                        is_favorite: is_fav_int == 1,
                        tags,
                    })
                },
            )
        } else {
            conn.query_row(
                "SELECT id, source_id, title, uploader, source_url, duration_secs, format_note, container, resolution, filesize_bytes, local_path, thumbnail_path, downloaded_at, is_favorite, tags_json FROM library WHERE source_url = ?1 LIMIT 1",
                params![url],
                |row| {
                    let tags_str: String = row.get(14)?;
                    let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
                    let is_fav_int: i32 = row.get(13)?;

                    Ok(LibraryItem {
                        id: row.get(0)?,
                        source_id: row.get(1)?,
                        title: row.get(2)?,
                        uploader: row.get(3)?,
                        source_url: row.get(4)?,
                        duration_secs: row.get(5)?,
                        format_note: row.get(6)?,
                        container: row.get(7)?,
                        resolution: row.get(8)?,
                        filesize_bytes: row.get::<_, i64>(9)? as u64,
                        local_path: row.get(10)?,
                        thumbnail_path: row.get(11)?,
                        downloaded_at: row.get(12)?,
                        is_favorite: is_fav_int == 1,
                        tags,
                    })
                },
            )
        };

        match query {
            Ok(item) => Ok(Some(item)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    // Settings
    pub fn get_settings(&self) -> Result<AppSettings, String> {
        let conn = self.conn.lock().unwrap();
        let res: SqlResult<String> = conn.query_row("SELECT value FROM settings WHERE key = 'app_settings'", [], |r| r.get(0));
        match res {
            Ok(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
            Err(_) => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('app_settings', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    // Presets
    pub fn get_presets(&self) -> Result<Vec<Preset>, String> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, name, description, preferred_container, preferred_video_codec, preferred_audio_codec, max_resolution, audio_only, extract_audio_format, embed_thumbnail, embed_subtitles, auto_fallback, is_default FROM presets").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |row| {
            Ok(Preset {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                preferred_container: row.get(3)?,
                preferred_video_codec: row.get(4)?,
                preferred_audio_codec: row.get(5)?,
                max_resolution: row.get(6)?,
                audio_only: row.get::<_, i32>(7)? == 1,
                extract_audio_format: row.get(8)?,
                embed_thumbnail: row.get::<_, i32>(9)? == 1,
                embed_subtitles: row.get::<_, i32>(10)? == 1,
                auto_fallback: row.get::<_, i32>(11)? == 1,
                is_default: row.get::<_, i32>(12)? == 1,
            })
        }).map_err(|e| e.to_string())?;

        let mut presets = Vec::new();
        for r in rows {
            if let Ok(p) = r {
                presets.push(p);
            }
        }
        Ok(presets)
    }

    pub fn save_preset(&self, preset: &Preset) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            r#"
            INSERT INTO presets (
                id, name, description, preferred_container, preferred_video_codec,
                preferred_audio_codec, max_resolution, audio_only, extract_audio_format,
                embed_thumbnail, embed_subtitles, auto_fallback, is_default
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                preferred_container = excluded.preferred_container,
                preferred_video_codec = excluded.preferred_video_codec,
                preferred_audio_codec = excluded.preferred_audio_codec,
                max_resolution = excluded.max_resolution,
                audio_only = excluded.audio_only,
                extract_audio_format = excluded.extract_audio_format,
                embed_thumbnail = excluded.embed_thumbnail,
                embed_subtitles = excluded.embed_subtitles,
                auto_fallback = excluded.auto_fallback,
                is_default = excluded.is_default
            "#,
            params![
                preset.id, preset.name, preset.description, preset.preferred_container,
                preset.preferred_video_codec, preset.preferred_audio_codec, preset.max_resolution,
                preset.audio_only as i32, preset.extract_audio_format,
                preset.embed_thumbnail as i32, preset.embed_subtitles as i32,
                preset.auto_fallback as i32, preset.is_default as i32
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_preset(&self, preset_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM presets WHERE id = ?1", params![preset_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // Diagnostics & logs
    pub fn add_log(&self, log: &LogEntry) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO diagnostic_logs (timestamp, level, correlation_id, message, technical_details) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![log.timestamp, log.level, log.correlation_id, log.message, log.technical_details],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_recent_logs(&self, limit: usize) -> Result<Vec<LogEntry>, String> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT timestamp, level, correlation_id, message, technical_details FROM diagnostic_logs ORDER BY id DESC LIMIT ?1").map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(LogEntry {
                timestamp: row.get(0)?,
                level: row.get(1)?,
                correlation_id: row.get(2)?,
                message: row.get(3)?,
                technical_details: row.get(4)?,
            })
        }).map_err(|e| e.to_string())?;

        let mut logs = Vec::new();
        for r in rows {
            if let Ok(l) = r {
                logs.push(l);
            }
        }
        Ok(logs)
    }
}
