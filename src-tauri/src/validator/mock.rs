use async_trait::async_trait;
use std::path::Path;
use crate::domain::errors::DownloadError;
use crate::domain::models::VerificationResult;
use super::traits::MediaValidator;

pub struct MockMediaValidator {
    pub should_pass: bool,
}

impl MockMediaValidator {
    pub fn new(should_pass: bool) -> Self {
        Self { should_pass }
    }
}

#[async_trait]
impl MediaValidator for MockMediaValidator {
    async fn verify(
        &self,
        _file_path: &Path,
        _expected_container: &str,
        _require_video: bool,
        _require_audio: bool,
    ) -> Result<VerificationResult, DownloadError> {
        if self.should_pass {
            Ok(VerificationResult {
                is_valid: true,
                file_exists: true,
                non_zero_size: true,
                container_readable: true,
                ffprobe_success: true,
                duration_matched: true,
                video_stream_ok: true,
                audio_stream_ok: true,
                detected_format: Some("mov,mp4,m4a,3gp,3g2,mj2".into()),
                detected_resolution: Some("1920x1080".into()),
                detected_duration_secs: Some(215.0),
                failure_reason: None,
            })
        } else {
            Ok(VerificationResult {
                is_valid: false,
                file_exists: true,
                non_zero_size: false,
                container_readable: false,
                ffprobe_success: false,
                duration_matched: false,
                video_stream_ok: false,
                audio_stream_ok: false,
                detected_format: None,
                detected_resolution: None,
                detected_duration_secs: None,
                failure_reason: Some("Mock validation simulated corruption".into()),
            })
        }
    }
}
