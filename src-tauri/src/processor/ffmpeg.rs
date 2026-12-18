use async_trait::async_trait;
use std::path::{Path, PathBuf};
use tokio::process::Command;
use crate::domain::errors::{DownloadError, ErrorCategory};
use super::traits::MediaProcessor;

pub struct FFmpegProcessor {
    executable_path: PathBuf,
}

impl FFmpegProcessor {
    pub fn new(custom_path: Option<&str>) -> Self {
        let exe = if let Some(p) = custom_path {
            PathBuf::from(p)
        } else {
            Self::find_ffmpeg()
        };

        Self { executable_path: exe }
    }

    pub fn find_ffmpeg() -> PathBuf {
        let candidates = [
            "ffmpeg",
            "ffmpeg.exe",
            r"C:\Program Files\ShareX\ffmpeg.exe",
            r"C:\ffmpeg\bin\ffmpeg.exe",
            r"C:\Program Files\ffmpeg\bin\ffmpeg.exe",
        ];

        for &c in &candidates {
            if let Ok(output) = std::process::Command::new(c).arg("-version").output() {
                if output.status.success() {
                    return PathBuf::from(c);
                }
            }
        }

        PathBuf::from("ffmpeg")
    }
}

#[async_trait]
impl MediaProcessor for FFmpegProcessor {
    async fn merge_video_audio(&self, video_path: &Path, audio_path: &Path, output_path: &Path) -> Result<(), DownloadError> {
        let output = Command::new(&self.executable_path)
            .arg("-y")
            .arg("-i").arg(video_path)
            .arg("-i").arg(audio_path)
            .arg("-c:v").arg("copy")
            .arg("-c:a").arg("aac")
            .arg("-shortest")
            .arg(output_path)
            .output()
            .await
            .map_err(|e| {
                DownloadError::new(
                    ErrorCategory::FfmpegMissing,
                    "Failed to execute FFmpeg merge.",
                    e.to_string(),
                    false,
                    vec!["Ensure FFmpeg is installed and accessible in Settings"],
                    Some(e.to_string()),
                )
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(DownloadError::new(
                ErrorCategory::ProcessingError,
                "FFmpeg stream merge failed.",
                stderr.clone(),
                true,
                vec!["Check source streams compatibility"],
                Some(stderr),
            ));
        }

        Ok(())
    }

    async fn extract_audio(&self, input_path: &Path, output_path: &Path, audio_format: &str, bitrate_kbps: Option<u32>) -> Result<(), DownloadError> {
        let mut cmd = Command::new(&self.executable_path);
        cmd.arg("-y").arg("-i").arg(input_path).arg("-vn");

        let b = bitrate_kbps.unwrap_or(320);
        if audio_format == "mp3" {
            cmd.arg("-c:a").arg("libmp3lame").arg("-b:a").arg(format!("{}k", b));
        } else if audio_format == "flac" {
            cmd.arg("-c:a").arg("flac");
        } else if audio_format == "m4a" || audio_format == "aac" {
            cmd.arg("-c:a").arg("aac").arg("-b:a").arg(format!("{}k", b));
        } else {
            cmd.arg("-c:a").arg("copy");
        }

        cmd.arg(output_path);

        let output = cmd.output().await.map_err(|e| {
            DownloadError::new(
                ErrorCategory::ProcessingError,
                "Audio extraction execution error.",
                e.to_string(),
                false,
                vec!["Check FFmpeg binary"],
                Some(e.to_string()),
            )
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(DownloadError::new(
                ErrorCategory::ProcessingError,
                "Audio extraction failed.",
                stderr.clone(),
                true,
                vec!["Try a different audio format"],
                Some(stderr),
            ));
        }

        Ok(())
    }

    async fn remux(&self, input_path: &Path, output_path: &Path) -> Result<(), DownloadError> {
        let output = Command::new(&self.executable_path)
            .arg("-y")
            .arg("-i").arg(input_path)
            .arg("-c").arg("copy")
            .arg(output_path)
            .output()
            .await
            .map_err(|e| {
                DownloadError::new(
                    ErrorCategory::ProcessingError,
                    "Failed to remux media container.",
                    e.to_string(),
                    false,
                    vec!["Ensure FFmpeg is available"],
                    Some(e.to_string()),
                )
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(DownloadError::new(
                ErrorCategory::ProcessingError,
                "Remuxing operation failed.",
                stderr.clone(),
                false,
                vec!["Select another container format"],
                Some(stderr),
            ));
        }

        Ok(())
    }

    async fn embed_thumbnail(&self, media_path: &Path, thumbnail_path: &Path, output_path: &Path) -> Result<(), DownloadError> {
        let output = Command::new(&self.executable_path)
            .arg("-y")
            .arg("-i").arg(media_path)
            .arg("-i").arg(thumbnail_path)
            .arg("-map").arg("0")
            .arg("-map").arg("1")
            .arg("-c").arg("copy")
            .arg("-disposition:v:1").arg("attached_pic")
            .arg(output_path)
            .output()
            .await
            .map_err(|e| {
                DownloadError::new(
                    ErrorCategory::ProcessingError,
                    "Failed to embed thumbnail.",
                    e.to_string(),
                    true,
                    vec!["Disable 'Embed thumbnail' in Settings"],
                    Some(e.to_string()),
                )
            })?;

        if !output.status.success() {
            // Non-critical: if embedding thumbnail fails, copy original
            std::fs::copy(media_path, output_path).ok();
        }

        Ok(())
    }
}
