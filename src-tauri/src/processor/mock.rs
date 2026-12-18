use async_trait::async_trait;
use std::path::Path;
use crate::domain::errors::DownloadError;
use super::traits::MediaProcessor;

pub struct MockMediaProcessor;

#[async_trait]
impl MediaProcessor for MockMediaProcessor {
    async fn merge_video_audio(&self, _video_path: &Path, _audio_path: &Path, output_path: &Path) -> Result<(), DownloadError> {
        std::fs::write(output_path, b"MOCK_MERGED_MEDIA").unwrap();
        Ok(())
    }

    async fn extract_audio(&self, _input_path: &Path, output_path: &Path, _audio_format: &str, _bitrate_kbps: Option<u32>) -> Result<(), DownloadError> {
        std::fs::write(output_path, b"MOCK_EXTRACTED_AUDIO").unwrap();
        Ok(())
    }

    async fn remux(&self, _input_path: &Path, output_path: &Path) -> Result<(), DownloadError> {
        std::fs::write(output_path, b"MOCK_REMUXED_MEDIA").unwrap();
        Ok(())
    }

    async fn embed_thumbnail(&self, _media_path: &Path, _thumbnail_path: &Path, output_path: &Path) -> Result<(), DownloadError> {
        std::fs::write(output_path, b"MOCK_MEDIA_WITH_THUMBNAIL").unwrap();
        Ok(())
    }
}
