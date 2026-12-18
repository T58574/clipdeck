use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCategory {
    InvalidUrl,
    UnsupportedProvider,
    SourceUnavailable,
    PrivateContent,
    AuthRequired,
    AgeRestricted,
    GeoRestricted,
    FormatUnavailable,
    ExtractorError,
    NetworkError,
    Timeout,
    RateLimit,
    PoTokenRequired,
    JsRuntimeMissing,
    FfmpegMissing,
    FfprobeMissing,
    DiskFull,
    PermissionDenied,
    FileExists,
    ProcessingError,
    ValidationError,
    Cancelled,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Error)]
#[serde(rename_all = "camelCase")]
#[error("{user_message} ({category:?}): {technical_message}")]
pub struct DownloadError {
    pub category: ErrorCategory,
    pub user_message: String,
    pub technical_message: String,
    pub recoverable: bool,
    pub suggested_actions: Vec<String>,
    pub original_error: Option<String>,
}

impl DownloadError {
    pub fn new(
        category: ErrorCategory,
        user_message: impl Into<String>,
        technical_message: impl Into<String>,
        recoverable: bool,
        suggested_actions: Vec<&str>,
        original_error: Option<String>,
    ) -> Self {
        Self {
            category,
            user_message: user_message.into(),
            technical_message: technical_message.into(),
            recoverable,
            suggested_actions: suggested_actions.into_iter().map(String::from).collect(),
            original_error,
        }
    }

    pub fn classify_from_stderr(raw_stderr: &str) -> Self {
        let lower = raw_stderr.to_lowercase();

        if lower.contains("ffmpeg is not installed") || lower.contains("ffmpeg not found") {
            return Self::new(
                ErrorCategory::FfmpegMissing,
                "FFmpeg is required for processing this media format.",
                raw_stderr,
                false,
                vec!["Install FFmpeg or configure its path in Settings -> Engines", "Try a format that does not require merging"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("ffprobe") && (lower.contains("not found") || lower.contains("not installed")) {
            return Self::new(
                ErrorCategory::FfprobeMissing,
                "FFprobe is required to verify the downloaded media integrity.",
                raw_stderr,
                false,
                vec!["Install FFprobe or configure its path in Settings -> Engines"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("javascript runtime") || lower.contains("ejs") || lower.contains("po token") {
            return Self::new(
                ErrorCategory::PoTokenRequired,
                "The media provider requires a JavaScript runtime or valid authentication token.",
                raw_stderr,
                false,
                vec!["Install Node.js or Deno on your system", "Check Settings -> Diagnostics for runtime status"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("sign in to confirm your age") || lower.contains("age-restricted") || lower.contains("age restricted") {
            return Self::new(
                ErrorCategory::AgeRestricted,
                "This content is age-restricted and requires account verification.",
                raw_stderr,
                false,
                vec!["Configure local browser cookies in Settings -> Authentication"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("sign in to confirm") || lower.contains("not a bot") || lower.contains("bot detection") || lower.contains("cookies-from-browser") || lower.contains("pass cookies") {
            return Self::new(
                ErrorCategory::AuthRequired,
                "YouTube requires authentication / cookies for this video (bot challenge / sign-in requested).",
                raw_stderr,
                true,
                vec![
                    "Ensure Android/iOS client fallback is active (default in 0xYTDownload)",
                    "Or configure your browser cookies in Settings -> Authentication & Cookies"
                ],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("failed to decrypt with dpapi") || lower.contains("app-bound") {
            return Self::new(
                ErrorCategory::AuthRequired,
                "Chrome on Windows locked cookie decryption (App-Bound encryption).",
                raw_stderr,
                true,
                vec![
                    "Select Edge or Firefox in Settings -> Authentication & Cookies",
                    "Or use an exported cookies.txt file"
                ],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("private video") || lower.contains("this video is private") {
            return Self::new(
                ErrorCategory::PrivateContent,
                "This media is marked as private by the creator.",
                raw_stderr,
                false,
                vec!["Verify you have permission to view this media", "Check the URL in your web browser"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("this video is not available in your country") || lower.contains("geo restricted") || lower.contains("blocked in your country") {
            return Self::new(
                ErrorCategory::GeoRestricted,
                "This media is geographically restricted and unavailable in your region.",
                raw_stderr,
                false,
                vec!["Check local network access rules or proxy settings"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("requested format not available") || lower.contains("no video formats found") {
            return Self::new(
                ErrorCategory::FormatUnavailable,
                "The requested format or quality stream is no longer available on the server.",
                raw_stderr,
                true,
                vec!["Enable 'Automatic fallback' in Settings", "Select another quality or audio-only preset"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("http error 429") || lower.contains("too many requests") || lower.contains("rate-limit") {
            return Self::new(
                ErrorCategory::RateLimit,
                "The media provider has temporarily rate-limited requests from your network.",
                raw_stderr,
                true,
                vec!["Wait a few minutes before retrying", "Reduce concurrent downloads in Settings"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("timed out") || lower.contains("connection timed out") || lower.contains("timeout") {
            return Self::new(
                ErrorCategory::Timeout,
                "Connection to the media server timed out.",
                raw_stderr,
                true,
                vec!["Check your internet connection", "Retry the download"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("network is unreachable") || lower.contains("name resolution") || lower.contains("connection refused") || lower.contains("failed to establish a new connection") {
            return Self::new(
                ErrorCategory::NetworkError,
                "Unable to connect to media host.",
                raw_stderr,
                true,
                vec!["Check your internet connection", "Verify network firewall permissions"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("no space left on device") || lower.contains("disk full") || lower.contains("there is not enough space") {
            return Self::new(
                ErrorCategory::DiskFull,
                "The destination disk does not have enough free space.",
                raw_stderr,
                false,
                vec!["Free up disk space on the target drive", "Change download directory in Settings"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("permission denied") || lower.contains("access is denied") {
            return Self::new(
                ErrorCategory::PermissionDenied,
                "Access to the destination folder was denied.",
                raw_stderr,
                false,
                vec!["Check folder write permissions", "Select a different download directory in Settings"],
                Some(raw_stderr.to_string()),
            );
        }

        if lower.contains("unsupported url") || lower.contains("is not a valid url") {
            return Self::new(
                ErrorCategory::InvalidUrl,
                "The provided URL syntax is not recognized as a valid media source.",
                raw_stderr,
                false,
                vec!["Double check the copied link", "Ensure the link starts with https://"],
                Some(raw_stderr.to_string()),
            );
        }

        Self::new(
            ErrorCategory::ExtractorError,
            "An extraction or processing error occurred.",
            raw_stderr,
            true,
            vec!["Try analyzing the URL again", "Check Diagnostics Center for engine updates"],
            Some(raw_stderr.to_string()),
        )
    }
}
