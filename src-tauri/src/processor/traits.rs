use async_trait::async_trait;
use std::path::Path;
use crate::domain::errors::DownloadError;

#[async_trait]
pub trait MediaProcessor: Send + Sync {
    async fn merge_video_audio(&self, video_path: &Path, audio_path: &Path, output_path: &Path) -> Result<(), DownloadError>;
    async fn extract_audio(&self, input_path: &Path, output_path: &Path, audio_format: &str, bitrate_kbps: Option<u32>) -> Result<(), DownloadError>;
    async fn remux(&self, input_path: &Path, output_path: &Path) -> Result<(), DownloadError>;
    async fn embed_thumbnail(&self, media_path: &Path, thumbnail_path: &Path, output_path: &Path) -> Result<(), DownloadError>;
}
