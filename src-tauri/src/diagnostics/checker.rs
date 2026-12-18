use chrono::Utc;
use std::path::{Path, PathBuf};
use std::process::Command;
use crate::domain::models::{DiagnosticItem, HealthStatus, SystemDiagnostic};
use crate::engine::YtDlpEngine;
use crate::processor::FFmpegProcessor;
use crate::security::SecuritySanitizer;
use crate::validator::FFprobeValidator;

pub struct DiagnosticsCenter;

impl DiagnosticsCenter {
    pub fn run_full_diagnostics(
        custom_yt_dlp: Option<&str>,
        custom_ffmpeg: Option<&str>,
        custom_ffprobe: Option<&str>,
        download_dir: &str,
    ) -> SystemDiagnostic {
        let mut items = Vec::new();
        let mut overall_healthy = true;

        // 1. Application Core
        items.push(DiagnosticItem {
            name: "0xYTDownload Core".into(),
            status: HealthStatus::Ok,
            version: Some(env!("CARGO_PKG_VERSION").into()),
            message: "Application core initialized successfully.".into(),
            executable_path: std::env::current_exe().ok().map(|p| p.to_string_lossy().to_string()),
            is_critical: true,
        });

        // 2. yt-dlp Engine
        let yt_exe = if let Some(p) = custom_yt_dlp {
            PathBuf::from(p)
        } else {
            YtDlpEngine::find_yt_dlp_executable()
        };

        if let Ok(out) = Command::new(&yt_exe).arg("--version").output() {
            if out.status.success() {
                let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                items.push(DiagnosticItem {
                    name: "Downloader Engine (yt-dlp)".into(),
                    status: HealthStatus::Ok,
                    version: Some(ver),
                    message: "Extraction engine operational.".into(),
                    executable_path: Some(yt_exe.to_string_lossy().to_string()),
                    is_critical: true,
                });
            } else {
                overall_healthy = false;
                items.push(DiagnosticItem {
                    name: "Downloader Engine (yt-dlp)".into(),
                    status: HealthStatus::Error,
                    version: None,
                    message: "yt-dlp returned non-zero exit code.".into(),
                    executable_path: Some(yt_exe.to_string_lossy().to_string()),
                    is_critical: true,
                });
            }
        } else {
            overall_healthy = false;
            items.push(DiagnosticItem {
                name: "Downloader Engine (yt-dlp)".into(),
                status: HealthStatus::Missing,
                version: None,
                message: "yt-dlp executable not found in PATH or standard locations.".into(),
                executable_path: None,
                is_critical: true,
            });
        }

        // 3. JavaScript Runtime (for YouTube EJS / PO Token challenges)
        let js_runtime = Self::detect_js_runtime();
        if let Some((name, ver, path)) = js_runtime {
            items.push(DiagnosticItem {
                name: format!("JavaScript Runtime ({})", name),
                status: HealthStatus::Ok,
                version: Some(ver),
                message: "JS runtime available for dynamic extractor evaluation.".into(),
                executable_path: Some(path),
                is_critical: false,
            });
        } else {
            items.push(DiagnosticItem {
                name: "JavaScript Runtime".into(),
                status: HealthStatus::Warning,
                version: None,
                message: "No Node.js/Deno/Bun detected. Advanced JS extractor challenges may fail.".into(),
                executable_path: None,
                is_critical: false,
            });
        }

        // 4. FFmpeg Processor
        let ffmpeg_exe = if let Some(p) = custom_ffmpeg {
            PathBuf::from(p)
        } else {
            FFmpegProcessor::find_ffmpeg()
        };

        if let Ok(out) = Command::new(&ffmpeg_exe).arg("-version").output() {
            if out.status.success() {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let first_line = stdout.lines().next().unwrap_or("FFmpeg");
                let ver = first_line.split_whitespace().nth(2).unwrap_or("detected").to_string();

                items.push(DiagnosticItem {
                    name: "Media Processor (FFmpeg)".into(),
                    status: HealthStatus::Ok,
                    version: Some(ver),
                    message: "Stream muxing, remuxing and transcoding ready.".into(),
                    executable_path: Some(ffmpeg_exe.to_string_lossy().to_string()),
                    is_critical: true,
                });
            } else {
                overall_healthy = false;
                items.push(DiagnosticItem {
                    name: "Media Processor (FFmpeg)".into(),
                    status: HealthStatus::Error,
                    version: None,
                    message: "FFmpeg executable returned an error.".into(),
                    executable_path: Some(ffmpeg_exe.to_string_lossy().to_string()),
                    is_critical: true,
                });
            }
        } else {
            overall_healthy = false;
            items.push(DiagnosticItem {
                name: "Media Processor (FFmpeg)".into(),
                status: HealthStatus::Missing,
                version: None,
                message: "FFmpeg not detected. Stream merging will be unavailable.".into(),
                executable_path: None,
                is_critical: true,
            });
        }

        // 5. FFprobe Validator
        let ffprobe_exe = if let Some(p) = custom_ffprobe {
            PathBuf::from(p)
        } else {
            FFprobeValidator::find_ffprobe()
        };

        if let Ok(out) = Command::new(&ffprobe_exe).arg("-version").output() {
            if out.status.success() {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let first_line = stdout.lines().next().unwrap_or("FFprobe");
                let ver = first_line.split_whitespace().nth(2).unwrap_or("detected").to_string();

                items.push(DiagnosticItem {
                    name: "Verification Engine (FFprobe)".into(),
                    status: HealthStatus::Ok,
                    version: Some(ver),
                    message: "Post-download media integrity inspection active.".into(),
                    executable_path: Some(ffprobe_exe.to_string_lossy().to_string()),
                    is_critical: false,
                });
            } else {
                items.push(DiagnosticItem {
                    name: "Verification Engine (FFprobe)".into(),
                    status: HealthStatus::Warning,
                    version: None,
                    message: "FFprobe error. Integrity validation will use fallback mode.".into(),
                    executable_path: Some(ffprobe_exe.to_string_lossy().to_string()),
                    is_critical: false,
                });
            }
        } else {
            items.push(DiagnosticItem {
                name: "Verification Engine (FFprobe)".into(),
                status: HealthStatus::Warning,
                version: None,
                message: "FFprobe not detected. File verification will use standard size checks.".into(),
                executable_path: None,
                is_critical: false,
            });
        }

        // 6. Storage & Permissions Check
        let dest = Path::new(download_dir);
        if let Err(e) = std::fs::create_dir_all(dest) {
            overall_healthy = false;
            items.push(DiagnosticItem {
                name: "Download Directory Storage".into(),
                status: HealthStatus::Error,
                version: None,
                message: format!("Cannot create or access download directory: {}", e),
                executable_path: Some(download_dir.to_string()),
                is_critical: true,
            });
        } else {
            // Test write permission with a temp probe
            let probe_file = dest.join(".write_test.tmp");
            if let Ok(_) = std::fs::write(&probe_file, b"OK") {
                let _ = std::fs::remove_file(&probe_file);
                items.push(DiagnosticItem {
                    name: "Download Directory Storage".into(),
                    status: HealthStatus::Ok,
                    version: None,
                    message: "Storage directory writable with adequate permissions.".into(),
                    executable_path: Some(download_dir.to_string()),
                    is_critical: true,
                });
            } else {
                overall_healthy = false;
                items.push(DiagnosticItem {
                    name: "Download Directory Storage".into(),
                    status: HealthStatus::Error,
                    version: None,
                    message: "Write permissions denied in download folder.".into(),
                    executable_path: Some(download_dir.to_string()),
                    is_critical: true,
                });
            }
        }

        SystemDiagnostic {
            overall_healthy,
            items,
            timestamp: Utc::now().to_rfc3339(),
            os_info: format!("{} {}", std::env::consts::OS, std::env::consts::FAMILY),
            arch_info: std::env::consts::ARCH.to_string(),
        }
    }

    fn detect_js_runtime() -> Option<(&'static str, String, String)> {
        // Test node
        if let Ok(out) = Command::new("node").arg("--version").output() {
            if out.status.success() {
                let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return Some(("Node.js", ver, "node".into()));
            }
        }

        // Test deno
        if let Ok(out) = Command::new("deno").arg("--version").output() {
            if out.status.success() {
                let ver = String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or("").trim().to_string();
                return Some(("Deno", ver, "deno".into()));
            }
        }

        // Test bun
        if let Ok(out) = Command::new("bun").arg("--version").output() {
            if out.status.success() {
                let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return Some(("Bun", ver, "bun".into()));
            }
        }

        None
    }

    pub fn generate_safe_report(diagnostic: &SystemDiagnostic) -> String {
        let mut report = String::new();
        report.push_str("========================================\n");
        report.push_str("0xYTDownload — System Diagnostic Report\n");
        report.push_str("========================================\n");
        report.push_str(&format!("Generated: {}\n", diagnostic.timestamp));
        report.push_str(&format!("OS: {} ({})\n", diagnostic.os_info, diagnostic.arch_info));
        report.push_str(&format!("Health Status: {}\n\n", if diagnostic.overall_healthy { "[OK] ALL SYSTEMS OPERATIONAL" } else { "[!] ATTENTION REQUIRED" }));

        report.push_str("SYSTEM COMPONENTS:\n");
        report.push_str("----------------------------------------\n");
        for item in &diagnostic.items {
            let status_badge = match item.status {
                HealthStatus::Ok => "[OK]",
                HealthStatus::Warning => "[WARN]",
                HealthStatus::Error => "[ERROR]",
                HealthStatus::Missing => "[MISSING]",
            };
            let ver = item.version.as_deref().unwrap_or("N/A");
            let safe_path = item.executable_path.as_deref().map(SecuritySanitizer::redact_secrets).unwrap_or_else(|| "N/A".into());

            report.push_str(&format!("{:<32} {:<9} (v{})\n", item.name, status_badge, ver));
            report.push_str(&format!("  Path:    {}\n", safe_path));
            report.push_str(&format!("  Details: {}\n\n", item.message));
        }

        report.push_str("========================================\n");
        report.push_str("Note: All sensitive user paths, tokens, and credentials have been redacted.\n");
        report.push_str("========================================\n");

        SecuritySanitizer::redact_secrets(&report)
    }
}
