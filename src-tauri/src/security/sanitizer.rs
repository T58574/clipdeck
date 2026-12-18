use regex::Regex;
use std::path::{Path, PathBuf};

pub struct SecuritySanitizer;

impl SecuritySanitizer {
    /// Sanitizes filename to prevent path traversal, reserved names, and illegal characters
    pub fn sanitize_filename(raw_name: &str, ext: &str) -> String {
        let input_name = if raw_name.contains("..") {
            Path::new(raw_name)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(raw_name)
        } else {
            raw_name
        };

        // Strip illegal chars: < > : " / \ | ? * and control chars
        let re_illegal = Regex::new(r#"[<>:"/\\|?*\x00-\x1F]"#).unwrap();
        let cleaned = re_illegal.replace_all(input_name, "_").to_string();

        // Strip trailing dots and spaces
        let trimmed = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());

        let mut sanitized = if trimmed.is_empty() {
            "media_file".to_string()
        } else {
            trimmed.to_string()
        };

        // Check Windows reserved device names
        let reserved_names = [
            "CON", "PRN", "AUX", "NUL",
            "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
            "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        ];

        let upper = sanitized.to_uppercase();
        if reserved_names.iter().any(|&r| r == upper) {
            sanitized = format!("{}_file", sanitized);
        }

        // Limit length to 180 chars to leave headroom for extension and full path
        if sanitized.len() > 180 {
            sanitized.truncate(180);
        }

        let clean_ext = ext.trim_start_matches('.');
        if clean_ext.is_empty() {
            sanitized
        } else {
            format!("{}.{}", sanitized, clean_ext)
        }
    }

    /// Resolves target download path ensuring it cannot escape target directory
    pub fn safe_destination_path(download_dir: &Path, filename: &str) -> Result<PathBuf, String> {
        let safe_name = Path::new(filename)
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| "Invalid filename format".to_string())?;

        let canonical_dir = download_dir
            .canonicalize()
            .unwrap_or_else(|_| download_dir.to_path_buf());

        let full_path = canonical_dir.join(safe_name);
        
        // Ensure no path traversal
        if full_path.starts_with(&canonical_dir) {
            Ok(full_path)
        } else {
            Err("Security violation: path traversal detected".to_string())
        }
    }

    /// Redacts tokens, cookies, auth headers and user paths from log messages and diagnostic outputs
    pub fn redact_secrets(input: &str) -> String {
        let mut redacted = input.to_string();

        // Redact Cookie values
        let re_cookie = Regex::new(r#"(?i)(cookie:\s*)[^\r\n]+"#).unwrap();
        redacted = re_cookie.replace_all(&redacted, "$1[REDACTED]").to_string();

        // Redact Authorization and Bearer headers
        let re_auth = Regex::new(r#"(?i)(authorization:\s*(?:bearer\s+)?[^\s]+|bearer\s+[^\s]+)"#).unwrap();
        redacted = re_auth.replace_all(&redacted, "[REDACTED]").to_string();

        // Redact YouTube PO tokens or tokens in URLs
        let re_token = Regex::new(r#"(?i)(po_token|token|access_token|secret|key)=([A-Za-z0-9\-_.~+/=]+)"#).unwrap();
        redacted = re_token.replace_all(&redacted, "$1=[REDACTED]").to_string();

        // Redact Windows user directories like C:\Users\<name>\ to C:\Users\[USER]\
        let re_user_win = Regex::new(r#"(?i)(c:\\users\\)[^\\]+"#).unwrap();
        redacted = re_user_win.replace_all(&redacted, "$1[USER]").to_string();

        // Redact Unix user directories /home/<name>/
        let re_user_unix = Regex::new(r#"(?i)(/home/)[^/]+"#).unwrap();
        redacted = re_user_unix.replace_all(&redacted, "$1[USER]").to_string();

        redacted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(SecuritySanitizer::sanitize_filename("test/video:1", "mp4"), "test_video_1.mp4");
        assert_eq!(SecuritySanitizer::sanitize_filename("CON", "mp4"), "CON_file.mp4");
        assert_eq!(SecuritySanitizer::sanitize_filename("../../../etc/passwd", "mkv"), "passwd.mkv");
        assert_eq!(SecuritySanitizer::sanitize_filename("   hello world...   ", "mp3"), "hello world.mp3");
    }

    #[test]
    fn test_redact_secrets() {
        let sample = "Authorization: Bearer secret_12345! from C:\\Users\\johndoe\\Videos";
        let redacted = SecuritySanitizer::redact_secrets(sample);
        assert!(!redacted.contains("secret_12345"));
        assert!(!redacted.contains("johndoe"));
    }
}
