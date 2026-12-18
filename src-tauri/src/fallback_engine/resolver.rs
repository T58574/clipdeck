use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::MediaFormat;
use crate::format_resolver::FormatScorer;

pub struct FallbackEngine;

impl FallbackEngine {
    pub fn resolve_download_stream(
        formats: &[MediaFormat],
        requested_format_id: &str,
        auto_fallback: bool,
    ) -> Result<(String, Option<String>), DownloadError> {
        // Direct match
        if let Some(target) = formats.iter().find(|f| f.id == requested_format_id) {
            if target.has_video && !target.has_audio {
                // Video-only stream needs pairing with best audio
                let audio = FormatScorer::best_audio_stream(formats);
                return Ok((target.id.clone(), audio.map(|a| a.id.clone())));
            } else {
                return Ok((target.id.clone(), None));
            }
        }

        // Target not found directly: check if auto_fallback is enabled
        if !auto_fallback {
            return Err(DownloadError::new(
                ErrorCategory::FormatUnavailable,
                "The requested format is unavailable, and Automatic Fallback is disabled.",
                format!("Format ID {} not found in format list", requested_format_id),
                true,
                vec!["Enable 'Automatic fallback' in Settings", "Select another available format"],
                None,
            ));
        }

        // Attempt fallback to best overall video + best audio
        if let Some(best_vid) = FormatScorer::best_video_stream(formats) {
            let best_aud = FormatScorer::best_audio_stream(formats);
            return Ok((best_vid.id.clone(), best_aud.map(|a| a.id.clone())));
        }

        // Attempt audio fallback
        if let Some(best_aud) = FormatScorer::best_audio_stream(formats) {
            return Ok((best_aud.id.clone(), None));
        }

        Err(DownloadError::new(
            ErrorCategory::FormatUnavailable,
            "No compatible video or audio streams could be resolved for this media.",
            "Fallback resolution failed completely: empty format list",
            false,
            vec!["Verify the media URL in your browser", "Check if provider is temporarily restricting stream extraction"],
            None,
        ))
    }
}
