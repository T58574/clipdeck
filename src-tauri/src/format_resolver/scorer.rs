use crate::domain::models::MediaFormat;

pub struct FormatScorer;

impl FormatScorer {
    pub fn score_and_enrich(mut format: MediaFormat) -> MediaFormat {
        let height = format.height.unwrap_or(0);
        let fps = format.fps.unwrap_or(30.0);
        let vcodec = format.video_codec.clone().unwrap_or_default().to_lowercase();
        let acodec = format.audio_codec.clone().unwrap_or_default().to_lowercase();
        let container = format.container.to_lowercase();

        // Calculate Quality Score
        let mut q_score = height as i32;
        if fps >= 50.0 {
            q_score += 150;
        }
        if format.hdr {
            q_score += 200;
        }
        if let Some(vbr) = format.video_bitrate {
            q_score += (vbr / 100.0) as i32;
        }
        if let Some(abr) = format.audio_bitrate {
            q_score += (abr / 10.0) as i32;
        }

        // Calculate Compatibility Score (0 - 100)
        let mut c_score = 70;
        if container == "mp4" {
            c_score += 20;
        } else if container == "mp3" || container == "m4a" {
            c_score += 25;
        } else if container == "webm" {
            c_score -= 10;
        }

        if vcodec.contains("avc") || vcodec.contains("h264") || vcodec.contains("h.264") {
            c_score += 10;
        } else if vcodec.contains("av01") || vcodec.contains("av1") {
            c_score -= 5; // requires newer hardware for smooth playback
        }

        if acodec.contains("mp4a") || acodec.contains("aac") || acodec.contains("mp3") {
            c_score += 10;
        }

        format.quality_score = q_score;
        format.compatibility_score = c_score.clamp(0, 100);

        // Resolution and human labels
        let res_label = if height > 0 {
            let fps_str = if fps >= 50.0 { format!("{}p{}", height, fps.round() as u32) } else { format!("{}p", height) };
            let hdr_str = if format.hdr { " HDR" } else { "" };
            format!("{}{}", fps_str, hdr_str)
        } else if format.has_audio && !format.has_video {
            if let Some(abr) = format.audio_bitrate {
                format!("Audio ({} kbps)", abr.round() as u32)
            } else {
                "Audio".to_string()
            }
        } else {
            "Unknown".to_string()
        };

        let human_label = if height >= 2160 {
            format!("4K UHD ({})", res_label)
        } else if height >= 1440 {
            format!("1440p QHD ({})", res_label)
        } else if height >= 1080 {
            format!("1080p FHD ({})", res_label)
        } else if height >= 720 {
            format!("720p HD ({})", res_label)
        } else if height >= 480 {
            format!("480p SD ({})", res_label)
        } else if format.has_audio && !format.has_video {
            format!("Audio • {}", format.extension.to_uppercase())
        } else {
            res_label.clone()
        };

        format.resolution_label = res_label;
        format.human_label = human_label;
        format
    }

    /// Finds the highest quality video stream
    pub fn best_video_stream(formats: &[MediaFormat]) -> Option<&MediaFormat> {
        formats
            .iter()
            .filter(|f| f.has_video)
            .max_by_key(|f| f.quality_score)
    }

    /// Finds the highest quality audio stream
    pub fn best_audio_stream(formats: &[MediaFormat]) -> Option<&MediaFormat> {
        formats
            .iter()
            .filter(|f| f.has_audio)
            .max_by_key(|f| {
                let abr = f.audio_bitrate.unwrap_or(0.0) as i32;
                let codec_bonus = if f.audio_codec.as_deref().unwrap_or("").contains("opus") {
                    50
                } else {
                    0
                };
                abr + codec_bonus
            })
    }

    /// Selects optimal curated format options for simplified UX
    pub fn curate_smart_options(formats: &[MediaFormat]) -> Vec<MediaFormat> {
        let mut results: Vec<MediaFormat> = Vec::new();
        let target_heights = [2160, 1440, 1080, 720, 480, 360];

        for &h in &target_heights {
            let candidates: Vec<&MediaFormat> = formats
                .iter()
                .filter(|f| f.has_video && f.height == Some(h))
                .collect();

            if let Some(best) = candidates.iter().max_by_key(|f| f.compatibility_score * 10 + f.quality_score / 100) {
                results.push((*best).clone());
            }
        }

        // Add best audio stream
        if let Some(best_audio) = Self::best_audio_stream(formats) {
            results.push(best_audio.clone());
        }

        results
    }
}
