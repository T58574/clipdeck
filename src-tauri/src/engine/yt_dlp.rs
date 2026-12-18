use async_trait::async_trait;
use regex::Regex;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;

use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::{Chapter, DownloadJob, DownloadProgress, MediaFormat, MediaMetadata, PlaylistItem, PlaylistInfo, SubtitleTrack};
use crate::format_resolver::FormatScorer;
use crate::security::SecuritySanitizer;
use super::traits::DownloaderEngine;

pub struct YtDlpEngine {
    executable_path: PathBuf,
    ffmpeg_dir: Option<PathBuf>,
}

impl YtDlpEngine {
    pub fn new(custom_path: Option<&str>, custom_ffmpeg_dir: Option<&str>) -> Self {
        let exe = if let Some(p) = custom_path {
            PathBuf::from(p)
        } else {
            Self::find_yt_dlp_executable()
        };

        let ffmpeg = custom_ffmpeg_dir.map(PathBuf::from).or_else(Self::find_ffmpeg_dir);

        Self {
            executable_path: exe,
            ffmpeg_dir: ffmpeg,
        }
    }

    pub fn find_yt_dlp_executable() -> PathBuf {
        // 1. Check local app bin directory (%LOCALAPPDATA%\0xYTDownload\bin\yt-dlp.exe)
        if let Some(local_dir) = dirs::data_local_dir() {
            let p = local_dir.join("0xYTDownload").join("bin").join("yt-dlp.exe");
            if p.exists() {
                return p;
            }
        }

        // 2. Check next to running executable
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(parent) = exe_path.parent() {
                let p = parent.join("yt-dlp.exe");
                if p.exists() {
                    return p;
                }
            }
        }

        // 3. Check current working directory
        if let Ok(cwd) = std::env::current_dir() {
            let p = cwd.join("yt-dlp.exe");
            if p.exists() {
                return p;
            }
        }

        let candidates = [
            "yt-dlp",
            "yt-dlp.exe",
            r"C:\Python314\Scripts\yt-dlp.exe",
            r"C:\Python313\Scripts\yt-dlp.exe",
            r"C:\Python312\Scripts\yt-dlp.exe",
            r"C:\Python311\Scripts\yt-dlp.exe",
            r"C:\Python310\Scripts\yt-dlp.exe",
        ];

        for &c in &candidates {
            if let Ok(output) = std::process::Command::new(c).arg("--version").output() {
                if output.status.success() {
                    return PathBuf::from(c);
                }
            }
        }

        PathBuf::from("yt-dlp")
    }

    pub fn find_ffmpeg_dir() -> Option<PathBuf> {
        // 1. Check local app bin directory (%LOCALAPPDATA%\0xYTDownload\bin)
        if let Some(local_dir) = dirs::data_local_dir() {
            let p = local_dir.join("0xYTDownload").join("bin");
            if p.join("ffmpeg.exe").exists() {
                return Some(p);
            }
        }

        // 2. Check next to running executable
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(parent) = exe_path.parent() {
                if parent.join("ffmpeg.exe").exists() {
                    return Some(parent.to_path_buf());
                }
            }
        }

        let candidates = [
            r"C:\Program Files\ShareX",
            r"C:\ffmpeg\bin",
            r"C:\Program Files\ffmpeg\bin",
        ];

        for &c in &candidates {
            let p = Path::new(c).join("ffmpeg.exe");
            if p.exists() {
                return Some(PathBuf::from(c));
            }
        }
        None
    }

    pub fn find_cookies_file(custom: Option<&str>) -> Option<PathBuf> {
        if let Some(c) = custom {
            let p = Path::new(c);
            if p.exists() && p.is_file() {
                return Some(p.to_path_buf());
            }
        }

        let candidates = [
            "www.youtube.com_cookies.txt",
            "cookies.txt",
            "youtube.com_cookies.txt",
        ];

        if let Ok(cwd) = std::env::current_dir() {
            for c in &candidates {
                let p = cwd.join(c);
                if p.exists() && p.is_file() {
                    return Some(p);
                }
            }
        }

        if let Some(down) = dirs::download_dir() {
            for c in &candidates {
                let p = down.join(c);
                if p.exists() && p.is_file() {
                    return Some(p);
                }
            }
        }

        None
    }
}

#[async_trait]
impl DownloaderEngine for YtDlpEngine {
    async fn get_version(&self) -> Result<String, DownloadError> {
        let output = Command::new(&self.executable_path)
            .arg("--version")
            .output()
            .await
            .map_err(|e| {
                DownloadError::new(
                    ErrorCategory::ExtractorError,
                    "Unable to execute yt-dlp binary.",
                    e.to_string(),
                    false,
                    vec!["Ensure yt-dlp is installed and available"],
                    Some(e.to_string()),
                )
            })?;

        if output.status.success() {
            let ver = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Ok(ver)
        } else {
            Err(DownloadError::new(
                ErrorCategory::ExtractorError,
                "yt-dlp returned non-zero exit code while checking version.",
                String::from_utf8_lossy(&output.stderr).to_string(),
                false,
                vec!["Check yt-dlp installation"],
                None,
            ))
        }
    }

    async fn extract_metadata(
        &self,
        url: &str,
        _cookies_browser: Option<&str>,
        cookies_file: Option<&str>,
    ) -> Result<MediaMetadata, DownloadError> {
        let mut cmd = Command::new(&self.executable_path);
        cmd.arg("--dump-single-json")
            .arg("--no-warnings")
            .arg("--no-playlist")
            .arg("--js-runtimes").arg("node")
            .arg("--remote-components").arg("ejs:github")
            .arg(url);

        if let Some(ffmpeg_dir) = &self.ffmpeg_dir {
            cmd.arg("--ffmpeg-location").arg(ffmpeg_dir.to_str().unwrap());
        }

        if let Some(cfile) = Self::find_cookies_file(cookies_file) {
            cmd.arg("--cookies").arg(cfile.to_str().unwrap());
        }

        let output = cmd.output().await.map_err(|e| {
            DownloadError::new(
                ErrorCategory::ExtractorError,
                "Failed to run media metadata extractor.",
                e.to_string(),
                true,
                vec!["Check internet connection", "Ensure yt-dlp binary path is valid"],
                Some(e.to_string()),
            )
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(DownloadError::classify_from_stderr(&stderr));
        }

        let json_str = String::from_utf8_lossy(&output.stdout);
        let val: Value = serde_json::from_str(&json_str).map_err(|e| {
            DownloadError::new(
                ErrorCategory::ExtractorError,
                "Failed to parse metadata returned by extractor.",
                e.to_string(),
                false,
                vec!["Try analyzing again"],
                Some(e.to_string()),
            )
        })?;

        let id = val.get("id").and_then(|v| v.as_str()).unwrap_or("media").to_string();
        let title = val.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled Media").to_string();
        let description = val.get("description").and_then(|v| v.as_str()).map(String::from);
        let uploader = val.get("uploader").or_else(|| val.get("channel")).and_then(|v| v.as_str()).map(String::from);
        let uploader_id = val.get("uploader_id").or_else(|| val.get("channel_id")).and_then(|v| v.as_str()).map(String::from);
        let channel_url = val.get("channel_url").or_else(|| val.get("uploader_url")).and_then(|v| v.as_str()).map(String::from);
        let duration = val.get("duration").and_then(|v| v.as_u64());
        let view_count = val.get("view_count").and_then(|v| v.as_u64());
        let upload_date = val.get("upload_date").and_then(|v| v.as_str()).map(String::from);
        let thumbnail_url = val.get("thumbnail").and_then(|v| v.as_str()).map(String::from);
        let is_live = val.get("is_live").and_then(|v| v.as_bool()).unwrap_or(false);

        // Parse formats
        let mut raw_formats: Vec<MediaFormat> = Vec::new();
        if let Some(formats_array) = val.get("formats").and_then(|v| v.as_array()) {
            for f in formats_array {
                let f_id = match f.get("format_id").and_then(|v| v.as_str()) {
                    Some(id) => id.to_string(),
                    None => continue,
                };

                let ext = f.get("ext").and_then(|v| v.as_str()).unwrap_or("mp4").to_string();
                let container = f.get("container").and_then(|v| v.as_str()).unwrap_or(&ext).to_string();
                let vcodec = f.get("vcodec").and_then(|v| v.as_str()).filter(|&c| c != "none").map(String::from);
                let acodec = f.get("acodec").and_then(|v| v.as_str()).filter(|&c| c != "none").map(String::from);
                let width = f.get("width").and_then(|v| v.as_u64()).map(|w| w as u32);
                let height = f.get("height").and_then(|v| v.as_u64()).map(|h| h as u32);
                let fps = f.get("fps").and_then(|v| v.as_f64());
                let vbr = f.get("vbr").and_then(|v| v.as_f64()).or_else(|| f.get("tbr").and_then(|v| v.as_f64()));
                let abr = f.get("abr").and_then(|v| v.as_f64());
                let filesize = f.get("filesize").and_then(|v| v.as_u64());
                let estimated_filesize = f.get("filesize_approx").and_then(|v| v.as_u64());
                let dynamic_range = f.get("dynamic_range").and_then(|v| v.as_str()).map(String::from);
                let hdr = dynamic_range.as_ref().map(|d| d.to_lowercase().contains("hdr")).unwrap_or(false);
                let protocol = f.get("protocol").and_then(|v| v.as_str()).unwrap_or("");
                let is_dash = protocol.contains("dash") || protocol.contains("m3u8");

                let has_video = vcodec.is_some() && height.unwrap_or(0) > 0;
                let has_audio = acodec.is_some();

                if !has_video && !has_audio {
                    continue;
                }

                let format = MediaFormat {
                    id: f_id,
                    format_note: f.get("format_note").and_then(|v| v.as_str()).map(String::from),
                    extension: ext,
                    container,
                    video_codec: vcodec,
                    audio_codec: acodec,
                    width,
                    height,
                    fps,
                    video_bitrate: vbr,
                    audio_bitrate: abr,
                    filesize,
                    estimated_filesize,
                    hdr,
                    dynamic_range,
                    has_video,
                    has_audio,
                    is_dash,
                    quality_score: 0,
                    compatibility_score: 0,
                    downloadability: true,
                    resolution_label: String::new(),
                    human_label: String::new(),
                };

                raw_formats.push(FormatScorer::score_and_enrich(format));
            }
        }

        // Subtitles
        let mut available_subtitles = Vec::new();
        if let Some(subs) = val.get("subtitles").and_then(|v| v.as_object()) {
            for (lang, tracks) in subs {
                if let Some(arr) = tracks.as_array() {
                    for track in arr {
                        let ext = track.get("ext").and_then(|v| v.as_str()).unwrap_or("vtt").to_string();
                        let name = track.get("name").and_then(|v| v.as_str()).map(String::from);
                        let sub_url = track.get("url").and_then(|v| v.as_str()).map(String::from);
                        available_subtitles.push(SubtitleTrack {
                            language: name.clone().unwrap_or_else(|| lang.clone()),
                            language_code: lang.clone(),
                            name,
                            ext,
                            url: sub_url,
                            is_auto_generated: false,
                        });
                    }
                }
            }
        }

        // Chapters
        let mut chapters = Vec::new();
        if let Some(chaps) = val.get("chapters").and_then(|v| v.as_array()) {
            for c in chaps {
                let chap_title = c.get("title").and_then(|v| v.as_str()).unwrap_or("Chapter").to_string();
                let start = c.get("start_time").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let end = c.get("end_time").and_then(|v| v.as_f64()).unwrap_or(0.0);
                chapters.push(Chapter { title: chap_title, start_time: start, end_time: end });
            }
        }

        let best_video = FormatScorer::best_video_stream(&raw_formats).map(|f| f.id.clone());
        let best_audio = FormatScorer::best_audio_stream(&raw_formats).map(|f| f.id.clone());
        let recommended = best_video.clone().or_else(|| best_audio.clone());

        Ok(MediaMetadata {
            id,
            title,
            description,
            uploader,
            uploader_id,
            channel_url,
            duration,
            view_count,
            upload_date,
            thumbnail_url,
            is_live,
            playlist_count: None,
            formats: raw_formats,
            available_subtitles,
            chapters,
            recommended_format_id: recommended,
            best_video_format_id: best_video,
            best_audio_format_id: best_audio,
        })
    }

    async fn extract_playlist(&self, url: &str) -> Result<PlaylistInfo, DownloadError> {
        let mut cmd = Command::new(&self.executable_path);
        cmd.arg("--dump-single-json")
            .arg("--flat-playlist")
            .arg("--no-warnings")
            .arg(url);

        let output = cmd.output().await.map_err(|e| {
            DownloadError::new(
                ErrorCategory::ExtractorError,
                "Failed to extract playlist information.",
                e.to_string(),
                true,
                vec!["Verify the playlist link"],
                Some(e.to_string()),
            )
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(DownloadError::classify_from_stderr(&stderr));
        }

        let json_str = String::from_utf8_lossy(&output.stdout);
        let val: Value = serde_json::from_str(&json_str).map_err(|e| {
            DownloadError::new(
                ErrorCategory::ExtractorError,
                "Failed to parse playlist data.",
                e.to_string(),
                false,
                vec!["Try analyzing again"],
                Some(e.to_string()),
            )
        })?;

        let id = val.get("id").and_then(|v| v.as_str()).unwrap_or("playlist").to_string();
        let title = val.get("title").and_then(|v| v.as_str()).unwrap_or("Media Playlist").to_string();
        let uploader = val.get("uploader").and_then(|v| v.as_str()).map(String::from);

        let mut items = Vec::new();
        if let Some(entries) = val.get("entries").and_then(|v| v.as_array()) {
            for (idx, entry) in entries.iter().enumerate() {
                let e_id = entry.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let e_url = entry.get("url").and_then(|v| v.as_str())
                    .or_else(|| entry.get("webpage_url").and_then(|v| v.as_str()))
                    .map(String::from)
                    .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={}", e_id));
                let e_title = entry.get("title").and_then(|v| v.as_str()).unwrap_or("Video").to_string();
                let e_duration = entry.get("duration").and_then(|v| v.as_u64());
                let e_thumb = entry.get("thumbnails").and_then(|t| t.as_array()).and_then(|arr| arr.last()).and_then(|t| t.get("url")).and_then(|u| u.as_str()).map(String::from);

                items.push(PlaylistItem {
                    index: (idx + 1) as u32,
                    id: e_id,
                    url: e_url,
                    title: e_title,
                    duration_secs: e_duration,
                    thumbnail_url: e_thumb,
                    is_available: true,
                    error_reason: None,
                });
            }
        }

        let video_count = items.len() as u32;

        Ok(PlaylistInfo {
            id,
            title,
            uploader,
            video_count,
            items,
        })
    }

    async fn download_stream(
        &self,
        job: &DownloadJob,
        _cookies_browser: Option<&str>,
        cookies_file: Option<&str>,
        on_progress: Box<dyn Fn(DownloadProgress) + Send + Sync>,
        mut cancel_rx: watch::Receiver<bool>,
    ) -> Result<String, DownloadError> {
        let dest_dir = Path::new(&job.download_dir);
        if !dest_dir.exists() {
            std::fs::create_dir_all(dest_dir).map_err(|e| {
                DownloadError::new(
                    ErrorCategory::PermissionDenied,
                    "Failed to create download directory.",
                    e.to_string(),
                    false,
                    vec!["Check folder permissions"],
                    Some(e.to_string()),
                )
            })?;
        }

        let sanitized_name = SecuritySanitizer::sanitize_filename(&job.title, &job.container);
        let out_template = dest_dir.join(format!("{}.%(ext)s", Path::new(&sanitized_name).file_stem().unwrap().to_str().unwrap()));
        let final_expected_file = dest_dir.join(&sanitized_name);

        let format_spec = if let (Some(v), Some(a)) = (&job.selected_video_format_id, &job.selected_audio_format_id) {
            if v == a || a.is_empty() {
                v.clone()
            } else if v.is_empty() {
                a.clone()
            } else {
                format!("{}+{}", v, a)
            }
        } else if !job.selected_format_id.is_empty() {
            job.selected_format_id.clone()
        } else {
            "bestvideo+bestaudio/best".to_string()
        };

        let mut cmd = Command::new(&self.executable_path);
        cmd.arg("-f").arg(&format_spec)
            .arg("-o").arg(out_template.to_str().unwrap())
            .arg("--newline")
            .arg("--no-mtime")
            .arg("--js-runtimes").arg("node")
            .arg("--remote-components").arg("ejs:github")
            .arg(&job.url);

        if let Some(ffmpeg_dir) = &self.ffmpeg_dir {
            cmd.arg("--ffmpeg-location").arg(ffmpeg_dir.to_str().unwrap())
                .arg("--embed-metadata")
                .arg("--embed-thumbnail");
        }

        if let Some(cfile) = Self::find_cookies_file(cookies_file) {
            cmd.arg("--cookies").arg(cfile.to_str().unwrap());
        }

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            DownloadError::new(
                ErrorCategory::ExtractorError,
                "Failed to spawn yt-dlp download process.",
                e.to_string(),
                false,
                vec!["Check system process permissions"],
                Some(e.to_string()),
            )
        })?;

        let stdout = child.stdout.take().expect("Child stdout piped");
        let stderr = child.stderr.take().expect("Child stderr piped");

        // Drain stderr asynchronously so child process never deadlocks on full buffer
        let stderr_lines = Arc::new(tokio::sync::Mutex::new(Vec::<String>::new()));
        let stderr_lines_clone = Arc::clone(&stderr_lines);
        tokio::spawn(async move {
            let mut err_reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = err_reader.next_line().await {
                let mut buf = stderr_lines_clone.lock().await;
                if buf.len() > 100 {
                    buf.remove(0);
                }
                buf.push(line);
            }
        });

        let mut reader = BufReader::new(stdout).lines();
        let re_progress = Regex::new(r#"\[download\]\s+([\d\.]+)%\s+of\s+~?([\d\.]+[KMGT]?i?B)\s+at\s+([\d\.]+[KMGT]?i?B/s)\s+ETA\s+([\d:]+)"#).unwrap();

        loop {
            tokio::select! {
                _ = cancel_rx.changed() => {
                    if *cancel_rx.borrow() {
                        let _ = child.kill().await;
                        return Err(DownloadError::new(
                            ErrorCategory::Cancelled,
                            "Download was cancelled by user.",
                            "Cancellation token triggered",
                            true,
                            vec!["Restart download when needed"],
                            None,
                        ));
                    }
                }
                line_res = reader.next_line() => {
                    match line_res {
                        Ok(Some(line)) => {
                            if let Some(caps) = re_progress.captures(&line) {
                                let percent: f64 = caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0.0);
                                let speed_str = caps.get(3).map(|m| m.as_str()).unwrap_or("");
                                let eta_str = caps.get(4).map(|m| m.as_str()).unwrap_or("00:00");

                                on_progress(DownloadProgress {
                                    stage: "DOWNLOADING".into(),
                                    percent,
                                    downloaded_bytes: 0,
                                    total_bytes: 0,
                                    speed_bytes_per_sec: 0,
                                    eta_seconds: 0,
                                    current_stream: "media".into(),
                                    message: format!("Downloading: {:.1}% at {} (ETA: {})", percent, speed_str, eta_str),
                                });
                            } else if line.contains("[Merger]") || line.contains("[ffmpeg]") {
                                on_progress(DownloadProgress {
                                    stage: "PROCESSING".into(),
                                    percent: 98.0,
                                    downloaded_bytes: 0,
                                    total_bytes: 0,
                                    speed_bytes_per_sec: 0,
                                    eta_seconds: 0,
                                    current_stream: "muxer".into(),
                                    message: "Merging streams with FFmpeg...".into(),
                                });
                            }
                        }
                        Ok(None) => break,
                        Err(_) => break,
                    }
                }
            }
        }

        let status = child.wait().await.map_err(|e| {
            DownloadError::new(
                ErrorCategory::ExtractorError,
                "Download process execution error.",
                e.to_string(),
                false,
                vec!["Retry the download"],
                Some(e.to_string()),
            )
        })?;

        // First check if target file exists regardless of non-fatal exit warnings
        if final_expected_file.exists() {
            return Ok(final_expected_file.to_string_lossy().to_string());
        }

        // Check if any matching file was created with matching stem
        let stem = Path::new(&sanitized_name).file_stem().unwrap().to_str().unwrap();
        if let Ok(entries) = std::fs::read_dir(dest_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(entry_stem) = path.file_stem().and_then(|s| s.to_str()) {
                    if entry_stem == stem && path.is_file() {
                        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                        if size > 1024 {
                            return Ok(path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }

        if !status.success() {
            let captured_err = {
                let buf = stderr_lines.lock().await;
                buf.join("\n")
            };
            return Err(DownloadError::new(
                ErrorCategory::ExtractorError,
                "Download failed.",
                if captured_err.is_empty() { format!("Exit code: {:?}", status.code()) } else { captured_err },
                true,
                vec!["Try another format or check internet connection"],
                None,
            ));
        }

        // Search for output file in destination
        if final_expected_file.exists() {
            Ok(final_expected_file.to_string_lossy().to_string())
        } else {
            // Find matched files with matching stem
            let stem = Path::new(&sanitized_name).file_stem().unwrap().to_str().unwrap();
            let mut found_path = None;
            if let Ok(entries) = std::fs::read_dir(dest_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Some(entry_stem) = path.file_stem().and_then(|s| s.to_str()) {
                        if entry_stem == stem {
                            found_path = Some(path.to_string_lossy().to_string());
                            break;
                        }
                    }
                }
            }

            found_path.ok_or_else(|| {
                DownloadError::new(
                    ErrorCategory::ValidationError,
                    "Downloaded file could not be found at target destination.",
                    format!("Target path {} does not exist", final_expected_file.display()),
                    false,
                    vec!["Verify destination folder permissions"],
                    None,
                )
            })
        }
    }
}
