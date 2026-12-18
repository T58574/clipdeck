use async_trait::async_trait;
use std::path::Path;
use crate::domain::errors::DownloadError;
use crate::domain::models::VerificationResult;

#[async_trait]
pub trait MediaValidator: Send + Sync {
    async fn verify(
        &self,
        file_path: &Path,
        expected_container: &str,
        require_video: bool,
        require_audio: bool,
    ) -> Result<VerificationResult, DownloadError>;
}
