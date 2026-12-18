use regex::Regex;
use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::{MediaSource, MediaType, ProviderType};

pub struct UrlParser;

impl UrlParser {
    pub fn parse(raw_input: &str) -> Result<MediaSource, DownloadError> {
        let trimmed = raw_input.trim();
        if trimmed.is_empty() {
            return Err(DownloadError::new(
                ErrorCategory::InvalidUrl,
                "Please enter a valid media URL.",
                "Empty URL provided",
                false,
                vec!["Paste a valid link into the input field"],
                None,
            ));
        }

        let normalized = if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
            format!("https://{}", trimmed)
        } else {
            trimmed.to_string()
        };

        // Validate basic URL structure with valid domain/host
        let url_regex = Regex::new(r#"^https?://[a-zA-Z0-9\-]+(?:\.[a-zA-Z0-9\-]+)+(?::\d+)?(?:/.*)?$"#).unwrap();
        if !url_regex.is_match(&normalized) {
            return Err(DownloadError::new(
                ErrorCategory::InvalidUrl,
                "The URL format is invalid.",
                format!("URL regex mismatch for input: {}", normalized),
                false,
                vec!["Check the URL syntax and try again"],
                None,
            ));
        }

        let (provider, media_type, raw_id) = Self::detect_provider_and_type(&normalized);

        Ok(MediaSource {
            provider,
            url: normalized.clone(),
            original_url: raw_input.to_string(),
            media_type,
            raw_id,
        })
    }

    fn detect_provider_and_type(url: &str) -> (ProviderType, MediaType, Option<String>) {
        let lower = url.to_lowercase();

        // YouTube detection
        if lower.contains("youtube.com") || lower.contains("youtu.be") {
            // Shorts
            if lower.contains("/shorts/") {
                let re_shorts = Regex::new(r#"/shorts/([a-zA-Z0-9_-]{11})"#).unwrap();
                let id = re_shorts.captures(url).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
                return (ProviderType::YouTube, MediaType::Shorts, id);
            }

            // Playlist
            if lower.contains("list=") {
                let re_list = Regex::new(r#"[?&]list=([a-zA-Z0-9_-]+)"#).unwrap();
                let list_id = re_list.captures(url).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
                return (ProviderType::YouTube, MediaType::Playlist, list_id);
            }

            // Channel
            if lower.contains("/channel/") || lower.contains("/c/") || lower.contains("/@") {
                return (ProviderType::YouTube, MediaType::Channel, None);
            }

            // Live
            if lower.contains("/live/") {
                return (ProviderType::YouTube, MediaType::LiveStream, None);
            }

            // Standard video
            let re_watch = Regex::new(r#"(?:v=|youtu\.be/|embed/)([a-zA-Z0-9_-]{11})"#).unwrap();
            let video_id = re_watch.captures(url).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
            return (ProviderType::YouTube, MediaType::SingleVideo, video_id);
        }

        // SoundCloud
        if lower.contains("soundcloud.com") {
            if lower.contains("/sets/") {
                return (ProviderType::SoundCloud, MediaType::Playlist, None);
            }
            return (ProviderType::SoundCloud, MediaType::Audio, None);
        }

        // Vimeo
        if lower.contains("vimeo.com") {
            let re_vimeo = Regex::new(r#"vimeo\.com/(?:channels/[^/]+/|groups/[^/]+/videos/|album/[^/]+/video/|video/|)(\d+)"#).unwrap();
            let id = re_vimeo.captures(url).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
            return (ProviderType::Vimeo, MediaType::SingleVideo, id);
        }

        // Twitch
        if lower.contains("twitch.tv") {
            if lower.contains("/videos/") {
                return (ProviderType::Twitch, MediaType::SingleVideo, None);
            }
            return (ProviderType::Twitch, MediaType::LiveStream, None);
        }

        // Bilibili
        if lower.contains("bilibili.com") {
            return (ProviderType::Bilibili, MediaType::SingleVideo, None);
        }

        // TikTok
        if lower.contains("tiktok.com") {
            return (ProviderType::TikTok, MediaType::Shorts, None);
        }

        // Reddit
        if lower.contains("reddit.com") || lower.contains("v.redd.it") {
            return (ProviderType::Reddit, MediaType::SingleVideo, None);
        }

        // Twitter / X
        if lower.contains("twitter.com") || lower.contains("x.com") {
            return (ProviderType::TwitterX, MediaType::SingleVideo, None);
        }

        (ProviderType::Generic, MediaType::SingleVideo, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_youtube_watch_parsing() {
        let res = UrlParser::parse("https://www.youtube.com/watch?v=dQw4w9WgXcQ").unwrap();
        assert_eq!(res.provider, ProviderType::YouTube);
        assert_eq!(res.media_type, MediaType::SingleVideo);
        assert_eq!(res.raw_id, Some("dQw4w9WgXcQ".to_string()));
    }

    #[test]
    fn test_youtube_shorts_parsing() {
        let res = UrlParser::parse("https://youtube.com/shorts/12345678901").unwrap();
        assert_eq!(res.provider, ProviderType::YouTube);
        assert_eq!(res.media_type, MediaType::Shorts);
    }

    #[test]
    fn test_soundcloud_parsing() {
        let res = UrlParser::parse("https://soundcloud.com/artist/track").unwrap();
        assert_eq!(res.provider, ProviderType::SoundCloud);
        assert_eq!(res.media_type, MediaType::Audio);
    }
}
