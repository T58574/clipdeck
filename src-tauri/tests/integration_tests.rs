use ytdownload_lib::domain::errors::{DownloadError, ErrorCategory};
use ytdownload_lib::domain::models::*;
use ytdownload_lib::security::SecuritySanitizer;
use ytdownload_lib::storage::Database;
use ytdownload_lib::url_intelligence::UrlParser;

#[test]
fn test_url_intelligence_detection() {
    let yt_video = UrlParser::parse("https://www.youtube.com/watch?v=dQw4w9WgXcQ").unwrap();
    assert_eq!(yt_video.provider, ProviderType::YouTube);
    assert_eq!(yt_video.media_type, MediaType::SingleVideo);
    assert_eq!(yt_video.raw_id, Some("dQw4w9WgXcQ".to_string()));

    let yt_shorts = UrlParser::parse("https://youtube.com/shorts/abcdefghijk").unwrap();
    assert_eq!(yt_shorts.provider, ProviderType::YouTube);
    assert_eq!(yt_shorts.media_type, MediaType::Shorts);

    let yt_playlist = UrlParser::parse("https://www.youtube.com/playlist?list=PL1234567890").unwrap();
    assert_eq!(yt_playlist.provider, ProviderType::YouTube);
    assert_eq!(yt_playlist.media_type, MediaType::Playlist);

    let soundcloud = UrlParser::parse("https://soundcloud.com/artist/song").unwrap();
    assert_eq!(soundcloud.provider, ProviderType::SoundCloud);
    assert_eq!(soundcloud.media_type, MediaType::Audio);

    let vimeo = UrlParser::parse("https://vimeo.com/123456789").unwrap();
    assert_eq!(vimeo.provider, ProviderType::Vimeo);
    assert_eq!(vimeo.raw_id, Some("123456789".to_string()));

    let invalid = UrlParser::parse("not-a-valid-url-input");
    assert!(invalid.is_err());
    assert_eq!(invalid.unwrap_err().category, ErrorCategory::InvalidUrl);
}

#[test]
fn test_security_sanitization_and_redaction() {
    assert_eq!(SecuritySanitizer::sanitize_filename("Con", "mp4"), "Con_file.mp4");
    assert_eq!(SecuritySanitizer::sanitize_filename("Aux", "mkv"), "Aux_file.mkv");
    assert_eq!(SecuritySanitizer::sanitize_filename("My:Cool?Video*Title", "mp4"), "My_Cool_Video_Title.mp4");
    assert_eq!(SecuritySanitizer::sanitize_filename("../../../secret", "mp4"), "secret.mp4");

    let text_with_secrets = "GET /api?token=secret12345&po_token=potoken999 HTTP/1.1\nCookie: session_token=xyz\nPath: C:\\Users\\Administrator\\Videos";
    let redacted = SecuritySanitizer::redact_secrets(text_with_secrets);
    assert!(!redacted.contains("secret12345"));
    assert!(!redacted.contains("potoken999"));
    assert!(!redacted.contains("xyz"));
    assert!(!redacted.contains("Administrator"));
}

#[test]
fn test_error_classification() {
    let ffmpeg_err = DownloadError::classify_from_stderr("ERROR: ffmpeg is not installed on the system");
    assert_eq!(ffmpeg_err.category, ErrorCategory::FfmpegMissing);
    assert!(!ffmpeg_err.recoverable);

    let rate_limit = DownloadError::classify_from_stderr("HTTP Error 429: Too Many Requests");
    assert_eq!(rate_limit.category, ErrorCategory::RateLimit);
    assert!(rate_limit.recoverable);

    let age_restricted = DownloadError::classify_from_stderr("Sign in to confirm your age");
    assert_eq!(age_restricted.category, ErrorCategory::AgeRestricted);

    let private_video = DownloadError::classify_from_stderr("This video is private");
    assert_eq!(private_video.category, ErrorCategory::PrivateContent);
}

#[test]
fn test_database_lifecycle_and_crash_recovery() {
    let db = Database::in_memory().unwrap();

    let job = DownloadJob {
        id: "job_test_1".into(),
        correlation_id: "JOB-TEST01".into(),
        url: "https://youtube.com/watch?v=123".into(),
        title: "Test Download".into(),
        thumbnail: None,
        uploader: Some("Test Channel".into()),
        duration_secs: Some(120),
        selected_format_id: "1080p".into(),
        selected_video_format_id: Some("1080p".into()),
        selected_audio_format_id: Some("audio".into()),
        container: "mp4".into(),
        resolution_label: "1080p60".into(),
        download_dir: "C:\\Downloads".into(),
        output_filename: "test.mp4".into(),
        final_path: None,
        status: JobLifecycleStatus::Downloading, // Interrupted state
        progress: DownloadProgress::default(),
        retry_count: 0,
        max_retries: 3,
        priority: 0,
        error: None,
        verification: None,
        created_at: "2026-08-21T00:00:00Z".into(),
        updated_at: "2026-08-21T00:00:00Z".into(),
        completed_at: None,
    };

    db.save_job(&job).unwrap();
    let jobs = db.get_all_jobs().unwrap();
    assert_eq!(jobs.len(), 1);

    // Duplicate check
    let dup = db.check_duplicate("https://youtube.com/watch?v=123", None).unwrap();
    assert!(dup.is_none()); // Not in library yet

    // Add to library
    let lib_item = LibraryItem {
        id: "lib_1".into(),
        source_id: "JOB-TEST01".into(),
        title: "Test Download".into(),
        uploader: Some("Test Channel".into()),
        source_url: "https://youtube.com/watch?v=123".into(),
        duration_secs: Some(120),
        format_note: Some("1080p".into()),
        container: "mp4".into(),
        resolution: Some("1080p".into()),
        filesize_bytes: 50_000_000,
        local_path: "C:\\Downloads\\test.mp4".into(),
        thumbnail_path: None,
        downloaded_at: "2026-08-21T00:05:00Z".into(),
        is_favorite: false,
        tags: vec!["Video".into()],
    };
    db.save_library_item(&lib_item).unwrap();

    let dup_after = db.check_duplicate("https://youtube.com/watch?v=123", None).unwrap();
    assert!(dup_after.is_some());
    assert_eq!(dup_after.unwrap().title, "Test Download");

    // Toggle favorite
    let is_fav = db.toggle_library_favorite("lib_1").unwrap();
    assert!(is_fav);
}

#[test]
fn test_format_scoring_and_stream_resolution() {
    use ytdownload_lib::format_resolver::FormatScorer;
    use ytdownload_lib::fallback_engine::FallbackEngine;

    let format_4k = FormatScorer::score_and_enrich(MediaFormat {
        id: "2160p".into(),
        format_note: Some("4K".into()),
        extension: "mp4".into(),
        container: "mp4".into(),
        video_codec: Some("av01".into()),
        audio_codec: None,
        width: Some(3840),
        height: Some(2160),
        fps: Some(60.0),
        video_bitrate: Some(18000.0),
        audio_bitrate: None,
        filesize: Some(1000000000),
        estimated_filesize: None,
        hdr: true,
        dynamic_range: Some("HDR10".into()),
        has_video: true,
        has_audio: false,
        is_dash: true,
        quality_score: 0,
        compatibility_score: 0,
        downloadability: true,
        resolution_label: String::new(),
        human_label: String::new(),
    });

    let format_audio = FormatScorer::score_and_enrich(MediaFormat {
        id: "audio-m4a".into(),
        format_note: Some("Audio".into()),
        extension: "m4a".into(),
        container: "m4a".into(),
        video_codec: None,
        audio_codec: Some("mp4a".into()),
        width: None,
        height: None,
        fps: None,
        video_bitrate: None,
        audio_bitrate: Some(256.0),
        filesize: Some(20000000),
        estimated_filesize: None,
        hdr: false,
        dynamic_range: None,
        has_video: false,
        has_audio: true,
        is_dash: true,
        quality_score: 0,
        compatibility_score: 0,
        downloadability: true,
        resolution_label: String::new(),
        human_label: String::new(),
    });

    assert!(format_4k.quality_score > 2000);
    assert_eq!(format_4k.resolution_label, "2160p60 HDR");

    let formats = vec![format_4k.clone(), format_audio.clone()];
    let (video_id, audio_id) = FallbackEngine::resolve_download_stream(&formats, "2160p", true).unwrap();
    assert_eq!(video_id, "2160p");
    assert_eq!(audio_id, Some("audio-m4a".to_string()));
}
