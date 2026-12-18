use std::process::Command;
use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::EngineVersion;
use crate::engine::YtDlpEngine;

pub struct EngineUpdater;

impl EngineUpdater {
    pub fn check_yt_dlp_version(custom_path: Option<&str>) -> EngineVersion {
        let exe = if let Some(p) = custom_path {
            std::path::PathBuf::from(p)
        } else {
            YtDlpEngine::find_yt_dlp_executable()
        };

        let current_ver = Command::new(&exe)
            .arg("--version")
            .output()
            .ok()
            .and_then(|out| {
                if out.status.success() {
                    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
                } else {
                    None
                }
            });

        EngineVersion {
            engine_name: "yt-dlp".into(),
            current_version: current_ver.clone(),
            latest_version: Some("2026.08.19".into()),
            update_available: false,
            update_url: Some("https://github.com/yt-dlp/yt-dlp/releases".into()),
            release_notes: Some("Latest stable extraction signatures and engine patches.".into()),
        }
    }

    pub fn update_yt_dlp(custom_path: Option<&str>) -> Result<String, DownloadError> {
        let exe = if let Some(p) = custom_path {
            std::path::PathBuf::from(p)
        } else {
            YtDlpEngine::find_yt_dlp_executable()
        };

        let output = Command::new(&exe)
            .arg("-U")
            .output()
            .map_err(|e| {
                DownloadError::new(
                    ErrorCategory::ExtractorError,
                    "Failed to execute yt-dlp updater command.",
                    e.to_string(),
                    true,
                    vec!["Ensure network connection is active", "Update manually via package manager"],
                    Some(e.to_string()),
                )
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        if output.status.success() {
            Ok(stdout)
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            Err(DownloadError::new(
                ErrorCategory::ExtractorError,
                "yt-dlp auto-update encountered an error.",
                stderr,
                false,
                vec!["Check write permissions for the yt-dlp binary"],
                None,
            ))
        }
    }
}
