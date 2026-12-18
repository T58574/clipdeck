use std::path::Path;
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

use crate::diagnostics::DiagnosticsCenter;
use crate::domain::errors::DownloadError;
use crate::domain::models::{
    AppSettings, BatchAnalysisResult, BatchItem, DownloadJob, DownloadProgress, EngineVersion,
    JobLifecycleStatus, LibraryItem, LogEntry, MediaMetadata, PlaylistInfo, Preset, QueueStats,
    SystemDiagnostic,
};
use crate::engine::DownloaderEngine;
use crate::queue::QueueManager;
use crate::storage::Database;
use crate::updater::EngineUpdater;
use crate::url_intelligence::UrlParser;

pub struct AppState {
    pub db: Arc<Database>,
    pub engine: Arc<dyn DownloaderEngine>,
    pub queue_manager: Arc<QueueManager>,
}

#[tauri::command]
pub async fn analyze_url(
    url: String,
    cookies_browser: Option<String>,
    state: State<'_, AppState>,
) -> Result<MediaMetadata, DownloadError> {
    let source = match UrlParser::parse(&url) {
        Ok(src) => src,
        Err(e) => {
            let log = LogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: "ERROR".into(),
                correlation_id: Some("URL-PARSE".into()),
                message: format!("URL validation failed: {}", e.user_message),
                technical_details: Some(e.technical_message.clone()),
            };
            let _ = state.db.add_log(&log);
            return Err(e);
        }
    };

    let settings = state.db.get_settings().unwrap_or_default();
    let browser = cookies_browser
        .as_deref()
        .or(settings.cookie_browser.as_deref());
    let cookies_file = settings.custom_cookies_file.as_deref();

    match state.engine.extract_metadata(&source.url, browser, cookies_file).await {
        Ok(meta) => {
            let log = LogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: "INFO".into(),
                correlation_id: Some(format!("META-{}", &meta.id)),
                message: format!("Successfully extracted metadata for: {}", meta.title),
                technical_details: Some(format!("Streams count: {}", meta.formats.len())),
            };
            let _ = state.db.add_log(&log);
            Ok(meta)
        }
        Err(e) => {
            let log = LogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: "ERROR".into(),
                correlation_id: Some("EXTRACTION".into()),
                message: format!("Extraction error: {}", e.user_message),
                technical_details: Some(e.technical_message.clone()),
            };
            let _ = state.db.add_log(&log);
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn extract_playlist(
    url: String,
    state: State<'_, AppState>,
) -> Result<PlaylistInfo, DownloadError> {
    let source = UrlParser::parse(&url)?;
    state.engine.extract_playlist(&source.url).await
}

#[tauri::command]
pub async fn analyze_batch(
    urls: Vec<String>,
    state: State<'_, AppState>,
) -> Result<BatchAnalysisResult, DownloadError> {
    let mut items = Vec::new();
    let mut available_count = 0;
    let mut unavailable_count = 0;
    let mut estimated_total_size = 0u64;

    let settings = state.db.get_settings().unwrap_or_default();
    let browser = settings.cookie_browser.as_deref();
    let cookies_file = settings.custom_cookies_file.as_deref();

    for url in urls {
        let clean_url = url.trim().to_string();
        if clean_url.is_empty() {
            continue;
        }

        let item_id = Uuid::new_v4().to_string();
        match UrlParser::parse(&clean_url) {
            Ok(src) => {
                match state.engine.extract_metadata(&src.url, browser, cookies_file).await {
                    Ok(meta) => {
                        let size = meta.formats.first().and_then(|f| f.filesize.or(f.estimated_filesize)).unwrap_or(0);
                        estimated_total_size += size;
                        available_count += 1;
                        items.push(BatchItem {
                            id: item_id,
                            url: clean_url,
                            status: "AVAILABLE".into(),
                            metadata: Some(meta),
                            error: None,
                        });
                    }
                    Err(e) => {
                        unavailable_count += 1;
                        items.push(BatchItem {
                            id: item_id,
                            url: clean_url,
                            status: "UNAVAILABLE".into(),
                            metadata: None,
                            error: Some(e),
                        });
                    }
                }
            }
            Err(e) => {
                unavailable_count += 1;
                items.push(BatchItem {
                    id: item_id,
                    url: clean_url,
                    status: "INVALID_URL".into(),
                    metadata: None,
                    error: Some(e),
                });
            }
        }
    }

    let total = items.len();
    Ok(BatchAnalysisResult {
        total,
        available_count,
        unavailable_count,
        estimated_total_size,
        items,
    })
}

#[tauri::command]
pub async fn start_download(
    url: String,
    title: String,
    thumbnail: Option<String>,
    uploader: Option<String>,
    duration_secs: Option<u64>,
    format_id: String,
    video_format_id: Option<String>,
    audio_format_id: Option<String>,
    container: String,
    resolution_label: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let settings = state.db.get_settings()?;
    let job_id = Uuid::new_v4().to_string();
    let correlation_id = format!("JOB-{}", &job_id[..8].to_uppercase());

    let job = DownloadJob {
        id: job_id.clone(),
        correlation_id,
        url,
        title: title.clone(),
        thumbnail,
        uploader,
        duration_secs,
        selected_format_id: format_id,
        selected_video_format_id: video_format_id,
        selected_audio_format_id: audio_format_id,
        container: container.clone(),
        resolution_label,
        download_dir: settings.download_dir,
        output_filename: format!("{}.{}", title, container),
        final_path: None,
        status: JobLifecycleStatus::Queued,
        progress: DownloadProgress::default(),
        retry_count: 0,
        max_retries: settings.max_retries,
        priority: 0,
        error: None,
        verification: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        completed_at: None,
    };

    state.queue_manager.add_job(job).await?;
    Ok(job_id)
}

#[tauri::command]
pub fn cancel_download(job_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.queue_manager.cancel_job(&job_id)
}

#[tauri::command]
pub fn pause_download(job_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.queue_manager.pause_job(&job_id)
}

#[tauri::command]
pub async fn resume_download(job_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.queue_manager.resume_job(&job_id).await
}

#[tauri::command]
pub async fn retry_download(job_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.queue_manager.retry_job(&job_id).await
}

#[tauri::command]
pub async fn retry_all_failed(state: State<'_, AppState>) -> Result<(), String> {
    state.queue_manager.retry_all_failed().await
}

#[tauri::command]
pub fn get_queue(state: State<'_, AppState>) -> Result<Vec<DownloadJob>, String> {
    state.db.get_all_jobs()
}

#[tauri::command]
pub fn clear_completed_queue(state: State<'_, AppState>) -> Result<(), String> {
    state.db.clear_completed_jobs()
}

#[tauri::command]
pub fn get_queue_stats(state: State<'_, AppState>) -> Result<QueueStats, String> {
    state.queue_manager.get_stats()
}

#[tauri::command]
pub fn get_library(
    search: Option<String>,
    filter: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<LibraryItem>, String> {
    state.db.get_library_items(search.as_deref(), filter.as_deref())
}

#[tauri::command]
pub fn delete_library_item(
    item_id: String,
    delete_file: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if delete_file {
        if let Ok(items) = state.db.get_library_items(None, None) {
            if let Some(item) = items.iter().find(|i| i.id == item_id) {
                let p = Path::new(&item.local_path);
                if p.exists() {
                    let _ = std::fs::remove_file(p);
                }
            }
        }
    }
    state.db.delete_library_item(&item_id)
}

#[tauri::command]
pub fn toggle_library_favorite(item_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    state.db.toggle_library_favorite(&item_id)
}

#[tauri::command]
pub fn check_duplicate(
    url: String,
    source_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Option<LibraryItem>, String> {
    state.db.check_duplicate(&url, source_id.as_deref())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.db.get_settings()
}

#[tauri::command]
pub fn save_settings(settings: AppSettings, state: State<'_, AppState>) -> Result<(), String> {
    state.db.save_settings(&settings)
}

#[tauri::command]
pub fn get_presets(state: State<'_, AppState>) -> Result<Vec<Preset>, String> {
    state.db.get_presets()
}

#[tauri::command]
pub fn save_preset(preset: Preset, state: State<'_, AppState>) -> Result<(), String> {
    state.db.save_preset(&preset)
}

#[tauri::command]
pub fn delete_preset(preset_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.db.delete_preset(&preset_id)
}

#[tauri::command]
pub fn run_diagnostics(state: State<'_, AppState>) -> Result<SystemDiagnostic, String> {
    let settings = state.db.get_settings().unwrap_or_default();
    Ok(DiagnosticsCenter::run_full_diagnostics(
        settings.custom_yt_dlp_path.as_deref(),
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
        &settings.download_dir,
    ))
}

#[tauri::command]
pub fn export_diagnostic_report(state: State<'_, AppState>) -> Result<String, String> {
    let diag = run_diagnostics(state)?;
    Ok(DiagnosticsCenter::generate_safe_report(&diag))
}

#[tauri::command]
pub fn get_engine_status(state: State<'_, AppState>) -> Result<EngineVersion, String> {
    let settings = state.db.get_settings().unwrap_or_default();
    Ok(EngineUpdater::check_yt_dlp_version(settings.custom_yt_dlp_path.as_deref()))
}

#[tauri::command]
pub fn update_engine(state: State<'_, AppState>) -> Result<String, DownloadError> {
    let settings = state.db.get_settings().unwrap_or_default();
    EngineUpdater::update_yt_dlp(settings.custom_yt_dlp_path.as_deref())
}

#[tauri::command]
pub fn get_diagnostic_logs(limit: usize, state: State<'_, AppState>) -> Result<Vec<LogEntry>, String> {
    state.db.get_recent_logs(limit)
}

#[tauri::command]
pub fn open_media_file(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn reveal_in_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg("/select,")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        let parent = Path::new(&path).parent().unwrap_or_else(|| Path::new("."));
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
