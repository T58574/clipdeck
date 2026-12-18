use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderType {
    YouTube,
    Vimeo,
    Twitch,
    SoundCloud,
    Bilibili,
    TikTok,
    Reddit,
    TwitterX,
    Generic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    SingleVideo,
    Audio,
    Playlist,
    Shorts,
    LiveStream,
    Channel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSource {
    pub provider: ProviderType,
    pub url: String,
    pub original_url: String,
    pub media_type: MediaType,
    pub raw_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTrack {
    pub language: String,
    pub language_code: String,
    pub name: Option<String>,
    pub ext: String,
    pub url: Option<String>,
    pub is_auto_generated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub title: String,
    pub start_time: f64,
    pub end_time: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaFormat {
    pub id: String,
    pub format_note: Option<String>,
    pub extension: String,
    pub container: String,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub video_bitrate: Option<f64>,
    pub audio_bitrate: Option<f64>,
    pub filesize: Option<u64>,
    pub estimated_filesize: Option<u64>,
    pub hdr: bool,
    pub dynamic_range: Option<String>,
    pub has_video: bool,
    pub has_audio: bool,
    pub is_dash: bool,
    pub quality_score: i32,
    pub compatibility_score: i32,
    pub downloadability: bool,
    pub resolution_label: String,
    pub human_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaMetadata {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub uploader: Option<String>,
    pub uploader_id: Option<String>,
    pub channel_url: Option<String>,
    pub duration: Option<u64>,
    pub view_count: Option<u64>,
    pub upload_date: Option<String>,
    pub thumbnail_url: Option<String>,
    pub is_live: bool,
    pub playlist_count: Option<u32>,
    pub formats: Vec<MediaFormat>,
    pub available_subtitles: Vec<SubtitleTrack>,
    pub chapters: Vec<Chapter>,
    pub recommended_format_id: Option<String>,
    pub best_video_format_id: Option<String>,
    pub best_audio_format_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JobLifecycleStatus {
    Queued,
    Analyzing,
    Ready,
    Downloading,
    Processing,
    Verifying,
    Completed,
    Failed,
    Cancelled,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub stage: String,
    pub percent: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_bytes_per_sec: u64,
    pub eta_seconds: u64,
    pub current_stream: String,
    pub message: String,
}

impl Default for DownloadProgress {
    fn default() -> Self {
        Self {
            stage: "QUEUED".into(),
            percent: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            speed_bytes_per_sec: 0,
            eta_seconds: 0,
            current_stream: "init".into(),
            message: "Waiting in queue...".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerificationResult {
    pub is_valid: bool,
    pub file_exists: bool,
    pub non_zero_size: bool,
    pub container_readable: bool,
    pub ffprobe_success: bool,
    pub duration_matched: bool,
    pub video_stream_ok: bool,
    pub audio_stream_ok: bool,
    pub detected_format: Option<String>,
    pub detected_resolution: Option<String>,
    pub detected_duration_secs: Option<f64>,
    pub failure_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJob {
    pub id: String,
    pub correlation_id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub uploader: Option<String>,
    pub duration_secs: Option<u64>,
    pub selected_format_id: String,
    pub selected_video_format_id: Option<String>,
    pub selected_audio_format_id: Option<String>,
    pub container: String,
    pub resolution_label: String,
    pub download_dir: String,
    pub output_filename: String,
    pub final_path: Option<String>,
    pub status: JobLifecycleStatus,
    pub progress: DownloadProgress,
    pub retry_count: u32,
    pub max_retries: u32,
    pub priority: i32,
    pub error: Option<super::errors::DownloadError>,
    pub verification: Option<VerificationResult>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadResult {
    pub job_id: String,
    pub output_path: String,
    pub filesize: u64,
    pub duration_secs: Option<f64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub resolution: Option<String>,
    pub verification: VerificationResult,
    pub completed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItem {
    pub id: String,
    pub source_id: String,
    pub title: String,
    pub uploader: Option<String>,
    pub source_url: String,
    pub duration_secs: Option<u64>,
    pub format_note: Option<String>,
    pub container: String,
    pub resolution: Option<String>,
    pub filesize_bytes: u64,
    pub local_path: String,
    pub thumbnail_path: Option<String>,
    pub downloaded_at: String,
    pub is_favorite: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub preferred_container: String,
    pub preferred_video_codec: Option<String>,
    pub preferred_audio_codec: Option<String>,
    pub max_resolution: Option<String>,
    pub audio_only: bool,
    pub extract_audio_format: Option<String>,
    pub embed_thumbnail: bool,
    pub embed_subtitles: bool,
    pub auto_fallback: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Ok,
    Warning,
    Error,
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticItem {
    pub name: String,
    pub status: HealthStatus,
    pub version: Option<String>,
    pub message: String,
    pub executable_path: Option<String>,
    pub is_critical: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemDiagnostic {
    pub overall_healthy: bool,
    pub items: Vec<DiagnosticItem>,
    pub timestamp: String,
    pub os_info: String,
    pub arch_info: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineVersion {
    pub engine_name: String,
    pub current_version: Option<String>,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub update_url: Option<String>,
    pub release_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub index: u32,
    pub id: String,
    pub url: String,
    pub title: String,
    pub duration_secs: Option<u64>,
    pub thumbnail_url: Option<String>,
    pub is_available: bool,
    pub error_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistInfo {
    pub id: String,
    pub title: String,
    pub uploader: Option<String>,
    pub video_count: u32,
    pub items: Vec<PlaylistItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchItem {
    pub id: String,
    pub url: String,
    pub status: String,
    pub metadata: Option<MediaMetadata>,
    pub error: Option<super::errors::DownloadError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchAnalysisResult {
    pub total: usize,
    pub available_count: usize,
    pub unavailable_count: usize,
    pub estimated_total_size: u64,
    pub items: Vec<BatchItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub download_dir: String,
    pub concurrent_downloads: usize,
    pub speed_limit_kbps: Option<u64>,
    pub auto_fallback: bool,
    pub embed_metadata: bool,
    pub embed_thumbnail: bool,
    pub embed_subtitles: bool,
    pub preferred_subtitle_lang: String,
    pub notification_on_complete: bool,
    pub custom_yt_dlp_path: Option<String>,
    pub custom_ffmpeg_path: Option<String>,
    pub custom_ffprobe_path: Option<String>,
    pub cookie_browser: Option<String>,
    pub custom_cookies_file: Option<String>,
    pub filename_template: String,
    pub max_retries: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        let download_dir = dirs::download_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .to_string_lossy()
            .to_string();

        Self {
            download_dir,
            concurrent_downloads: 3,
            speed_limit_kbps: None,
            auto_fallback: true,
            embed_metadata: true,
            embed_thumbnail: true,
            embed_subtitles: false,
            preferred_subtitle_lang: "en".into(),
            notification_on_complete: true,
            custom_yt_dlp_path: None,
            custom_ffmpeg_path: None,
            custom_ffprobe_path: None,
            cookie_browser: None,
            custom_cookies_file: None,
            filename_template: "%(title)s.%(ext)s".into(),
            max_retries: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub correlation_id: Option<String>,
    pub message: String,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueStats {
    pub total_jobs: usize,
    pub queued_count: usize,
    pub active_count: usize,
    pub completed_count: usize,
    pub failed_count: usize,
    pub overall_speed_bytes_per_sec: u64,
    pub total_downloaded_bytes: u64,
}
