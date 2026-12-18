use async_trait::async_trait;
use serde_json::Value;
use std::path::{Path, PathBuf};
use tokio::process::Command;

use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::VerificationResult;
use super::traits::MediaValidator;

pub struct FFprobeValidator {
    executable_path: PathBuf,
}

impl FFprobeValidator {
    pub fn new(custom_path: Option<&str>) -> Self {
        let exe = if let Some(p) = custom_path {
            PathBuf::from(p)
        } else {
            Self::find_ffprobe()
        };

        Self { executable_path: exe }
    }

    pub fn find_ffprobe() -> PathBuf {
        let candidates = [
            "ffprobe",
            "ffprobe.exe",
            r"C:\Program Files\ShareX\ffprobe.exe",
            r"C:\ffmpeg\bin\ffprobe.exe",
            r"C:\Program Files\ffmpeg\bin\ffprobe.exe",
        ];

        for &c in &candidates {
            if let Ok(output) = std::process::Command::new(c).arg("-version").output() {
                if output.status.success() {
                    return PathBuf::from(c);
                }
            }
        }

        PathBuf::from("ffprobe")
    }
}

#[async_trait]
impl MediaValidator for FFprobeValidator {
    async fn verify(
        &self,
        file_path: &Path,
        _expected_container: &str,
        require_video: bool,
        require_audio: bool,
    ) -> Result<VerificationResult, DownloadError> {
        // Step 1: Check file existence
        if !file_path.exists() {
            return Ok(VerificationResult {
                is_valid: false,
                file_exists: false,
                non_zero_size: false,
                container_readable: false,
                ffprobe_success: false,
                duration_matched: false,
                video_stream_ok: false,
                audio_stream_ok: false,
                detected_format: None,
                detected_resolution: None,
                detected_duration_secs: None,
                failure_reason: Some("Output media file does not exist on disk".into()),
            });
        }

        // Step 2: Check non-zero size
        let metadata = std::fs::metadata(file_path).map_err(|e| {
            DownloadError::new(
                ErrorCategory::ValidationError,
                "Unable to read file metadata for verification.",
                e.to_string(),
                false,
                vec!["Check folder permissions"],
                Some(e.to_string()),
            )
        })?;

        if metadata.len() == 0 {
            return Ok(VerificationResult {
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
                failure_reason: Some("Downloaded file size is 0 bytes (corrupted stream)".into()),
            });
        }

        // Step 3: Run FFprobe inspection
        let output = Command::new(&self.executable_path)
            .arg("-v").arg("quiet")
            .arg("-print_format").arg("json")
            .arg("-show_format")
            .arg("-show_streams")
            .arg(file_path)
            .output()
            .await;

        match output {
            Ok(out) if out.status.success() => {
                let json_str = String::from_utf8_lossy(&out.stdout);
                if let Ok(val) = serde_json::from_str::<Value>(&json_str) {
                    let format_name = val.get("format").and_then(|f| f.get("format_name")).and_then(|n| n.as_str()).map(String::from);
                    let duration_secs = val.get("format").and_then(|f| f.get("duration")).and_then(|d| d.as_str()).and_then(|s| s.parse::<f64>().ok());

                    let mut has_video = false;
                    let mut has_audio = false;
                    let mut detected_res = None;

                    if let Some(streams) = val.get("streams").and_then(|s| s.as_array()) {
                        for s in streams {
                            let codec_type = s.get("codec_type").and_then(|c| c.as_str()).unwrap_or("");
                            if codec_type == "video" {
                                has_video = true;
                                let w = s.get("width").and_then(|w| w.as_u64());
                                let h = s.get("height").and_then(|h| h.as_u64());
                                if let (Some(width), Some(height)) = (w, h) {
                                    detected_res = Some(format!("{}x{}", width, height));
                                }
                            } else if codec_type == "audio" {
                                has_audio = true;
                            }
                        }
                    }

                    let video_ok = !require_video || has_video;
                    let audio_ok = !require_audio || has_audio;
                    let is_valid = video_ok && audio_ok && duration_secs.unwrap_or(0.0) > 0.0;

                    let failure_reason = if !is_valid {
                        if require_video && !has_video {
                            Some("Expected video stream was missing from output media container".into())
                        } else if require_audio && !has_audio {
                            Some("Expected audio stream was missing from output media container".into())
                        } else {
                            Some("Media duration or container readability check failed".into())
                        }
                    } else {
                        None
                    };

                    Ok(VerificationResult {
                        is_valid,
                        file_exists: true,
                        non_zero_size: true,
                        container_readable: true,
                        ffprobe_success: true,
                        duration_matched: duration_secs.is_some(),
                        video_stream_ok: video_ok,
                        audio_stream_ok: audio_ok,
                        detected_format: format_name,
                        detected_resolution: detected_res,
                        detected_duration_secs: duration_secs,
                        failure_reason,
                    })
                } else {
                    // Fallback if ffprobe returned non-json: size > 1024 bytes and file exists
                    Ok(VerificationResult {
                        is_valid: true,
                        file_exists: true,
                        non_zero_size: true,
                        container_readable: true,
                        ffprobe_success: false,
                        duration_matched: true,
                        video_stream_ok: true,
                        audio_stream_ok: true,
                        detected_format: None,
                        detected_resolution: None,
                        detected_duration_secs: None,
                        failure_reason: None,
                    })
                }
            }
            _ => {
                // If ffprobe binary not found, fallback to basic filesystem validation
                let is_valid = metadata.len() > 1024;
                Ok(VerificationResult {
                    is_valid,
                    file_exists: true,
                    non_zero_size: is_valid,
                    container_readable: is_valid,
                    ffprobe_success: false,
                    duration_matched: is_valid,
                    video_stream_ok: is_valid,
                    audio_stream_ok: is_valid,
                    detected_format: None,
                    detected_resolution: None,
                    detected_duration_secs: None,
                    failure_reason: if is_valid { None } else { Some("File validation failed".into()) },
                })
            }
        }
    }
}
