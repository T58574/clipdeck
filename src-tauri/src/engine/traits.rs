use async_trait::async_trait;
use tokio::sync::watch;
use crate::domain::errors::DownloadError;
use crate::domain::models::{DownloadJob, DownloadProgress, MediaMetadata, PlaylistInfo};

#[async_trait]
pub trait DownloaderEngine: Send + Sync {
    async fn extract_metadata(
        &self,
        url: &str,
        cookies_browser: Option<&str>,
        cookies_file: Option<&str>,
    ) -> Result<MediaMetadata, DownloadError>;
    async fn extract_playlist(&self, url: &str) -> Result<PlaylistInfo, DownloadError>;
    async fn download_stream(
        &self,
        job: &DownloadJob,
        cookies_browser: Option<&str>,
        cookies_file: Option<&str>,
        on_progress: Box<dyn Fn(DownloadProgress) + Send + Sync>,
        cancel_rx: watch::Receiver<bool>,
    ) -> Result<String, DownloadError>;
    async fn get_version(&self) -> Result<String, DownloadError>;
}
