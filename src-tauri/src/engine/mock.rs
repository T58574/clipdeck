use async_trait::async_trait;
use tokio::sync::watch;
use std::time::Duration;
use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::{Chapter, DownloadJob, DownloadProgress, MediaFormat, MediaMetadata, PlaylistInfo};
use super::traits::DownloaderEngine;

pub struct MockDownloaderEngine {
    pub simulate_error: bool,
}

impl MockDownloaderEngine {
    pub fn new(simulate_error: bool) -> Self {
        Self { simulate_error }
    }
}

#[async_trait]
impl DownloaderEngine for MockDownloaderEngine {
    async fn get_version(&self) -> Result<String, DownloadError> {
        Ok("2026.08.19-mock".into())
    }

    async fn extract_metadata(
        &self,
        _url: &str,
        _cookies_browser: Option<&str>,
        _cookies_file: Option<&str>,
    ) -> Result<MediaMetadata, DownloadError> {
        if self.simulate_error {
            return Err(DownloadError::new(
                ErrorCategory::SourceUnavailable,
                "Mock simulated source unavailable error.",
                "Source 404 in mock engine",
                true,
                vec!["Check URL"],
                None,
            ));
        }

        let formats = vec![
            MediaFormat {
                id: "2160p".into(),
                format_note: Some("4K UHD".into()),
                extension: "mp4".into(),
                container: "mp4".into(),
                video_codec: Some("av01.0.12M.08".into()),
                audio_codec: None,
                width: Some(3840),
                height: Some(2160),
                fps: Some(60.0),
                video_bitrate: Some(18000.0),
                audio_bitrate: None,
                filesize: Some(1500000000),
                estimated_filesize: Some(1500000000),
                hdr: true,
                dynamic_range: Some("HDR10".into()),
                has_video: true,
                has_audio: false,
                is_dash: true,
                quality_score: 2400,
                compatibility_score: 85,
                downloadability: true,
                resolution_label: "2160p60 HDR".into(),
                human_label: "4K UHD (2160p60 HDR)".into(),
            },
            MediaFormat {
                id: "1080p".into(),
                format_note: Some("1080p FHD".into()),
                extension: "mp4".into(),
                container: "mp4".into(),
                video_codec: Some("avc1.640028".into()),
                audio_codec: None,
                width: Some(1920),
                height: Some(1080),
                fps: Some(60.0),
                video_bitrate: Some(4500.0),
                audio_bitrate: None,
                filesize: Some(420000000),
                estimated_filesize: Some(420000000),
                hdr: false,
                dynamic_range: None,
                has_video: true,
                has_audio: false,
                is_dash: true,
                quality_score: 1300,
                compatibility_score: 100,
                downloadability: true,
                resolution_label: "1080p60".into(),
                human_label: "1080p FHD (1080p60)".into(),
            },
            MediaFormat {
                id: "audio-best".into(),
                format_note: Some("High Quality Audio".into()),
                extension: "m4a".into(),
                container: "m4a".into(),
                video_codec: None,
                audio_codec: Some("mp4a.40.2".into()),
                width: None,
                height: None,
                fps: None,
                video_bitrate: None,
                audio_bitrate: Some(256.0),
                filesize: Some(25000000),
                estimated_filesize: Some(25000000),
                hdr: false,
                dynamic_range: None,
                has_video: false,
                has_audio: true,
                is_dash: true,
                quality_score: 300,
                compatibility_score: 95,
                downloadability: true,
                resolution_label: "Audio (256 kbps)".into(),
                human_label: "Audio • M4A".into(),
            },
        ];

        Ok(MediaMetadata {
            id: "mock_123".into(),
            title: "Mock Demonstration Media Stream 4K".into(),
            description: Some("Comprehensive mock metadata for automated test verification.".into()),
            uploader: Some("Studio Production".into()),
            uploader_id: Some("UC_mock_production".into()),
            channel_url: Some("https://youtube.com/@mock".into()),
            duration: Some(215),
            view_count: Some(1024000),
            upload_date: Some("20260801".into()),
            thumbnail_url: Some("https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?w=800".into()),
            is_live: false,
            playlist_count: None,
            formats,
            available_subtitles: Vec::new(),
            chapters: vec![
                Chapter { title: "Introduction".into(), start_time: 0.0, end_time: 45.0 },
                Chapter { title: "Main Demonstration".into(), start_time: 45.0, end_time: 180.0 },
                Chapter { title: "Conclusion".into(), start_time: 180.0, end_time: 215.0 },
            ],
            recommended_format_id: Some("1080p".into()),
            best_video_format_id: Some("2160p".into()),
            best_audio_format_id: Some("audio-best".into()),
        })
    }

    async fn extract_playlist(&self, _url: &str) -> Result<PlaylistInfo, DownloadError> {
        Ok(PlaylistInfo {
            id: "mock_playlist".into(),
            title: "Mock Playlist Showcase".into(),
            uploader: Some("Studio Production".into()),
            video_count: 3,
            items: Vec::new(),
        })
    }

    async fn download_stream(
        &self,
        job: &DownloadJob,
        _cookies_browser: Option<&str>,
        _cookies_file: Option<&str>,
        on_progress: Box<dyn Fn(DownloadProgress) + Send + Sync>,
        mut cancel_rx: watch::Receiver<bool>,
    ) -> Result<String, DownloadError> {
        for step in 1..=5 {
            tokio::select! {
                _ = cancel_rx.changed() => {
                    if *cancel_rx.borrow() {
                        return Err(DownloadError::new(
                            ErrorCategory::Cancelled,
                            "Cancelled by user.",
                            "Mock cancel",
                            true,
                            vec![],
                            None,
                        ));
                    }
                }
                _ = tokio::time::sleep(Duration::from_millis(50)) => {
                    let percent = (step as f64) * 20.0;
                    on_progress(DownloadProgress {
                        stage: if percent < 100.0 { "DOWNLOADING".into() } else { "PROCESSING".into() },
                        percent,
                        downloaded_bytes: (step * 50_000_000) as u64,
                        total_bytes: 250_000_000,
                        speed_bytes_per_sec: 12_500_000,
                        eta_seconds: (5 - step) * 2,
                        current_stream: "video+audio".into(),
                        message: format!("Mock downloading {}%", percent),
                    });
                }
            }
        }

        let mock_file = std::env::temp_dir().join(format!("{}.mp4", job.id));
        std::fs::write(&mock_file, b"MOCK_MEDIA_CONTENT_DATA").unwrap();

        Ok(mock_file.to_string_lossy().to_string())
    }
}
