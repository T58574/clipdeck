use chrono::Utc;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::sync::{watch, Semaphore};
use tauri::{AppHandle, Emitter};

use crate::domain::errors::{DownloadError, ErrorCategory};
use crate::domain::models::{
    DownloadJob, DownloadProgress, JobLifecycleStatus, LibraryItem, LogEntry, QueueStats,
};
use crate::engine::DownloaderEngine;
use crate::processor::MediaProcessor;
use crate::storage::Database;
use crate::validator::MediaValidator;

pub struct QueueManager {
    db: Arc<Database>,
    engine: Arc<dyn DownloaderEngine>,
    processor: Arc<dyn MediaProcessor>,
    validator: Arc<dyn MediaValidator>,
    cancel_senders: Arc<Mutex<HashMap<String, watch::Sender<bool>>>>,
    semaphore: Arc<Semaphore>,
    app_handle: Option<AppHandle>,
}

impl QueueManager {
    pub fn new(
        db: Arc<Database>,
        engine: Arc<dyn DownloaderEngine>,
        processor: Arc<dyn MediaProcessor>,
        validator: Arc<dyn MediaValidator>,
        app_handle: Option<AppHandle>,
    ) -> Self {
        let concurrent = db.get_settings().map(|s| s.concurrent_downloads).unwrap_or(3);
        Self {
            db,
            engine,
            processor,
            validator,
            cancel_senders: Arc::new(Mutex::new(HashMap::new())),
            semaphore: Arc::new(Semaphore::new(concurrent)),
            app_handle,
        }
    }

    pub fn set_app_handle(&mut self, handle: AppHandle) {
        self.app_handle = Some(handle);
    }

    pub async fn add_job(&self, mut job: DownloadJob) -> Result<(), String> {
        job.status = JobLifecycleStatus::Queued;
        job.created_at = Utc::now().to_rfc3339();
        job.updated_at = Utc::now().to_rfc3339();
        self.db.save_job(&job)?;

        self.emit_job_event("job_status_changed", &job);
        self.spawn_worker(job.id.clone());
        Ok(())
    }

    pub fn cancel_job(&self, job_id: &str) -> Result<(), String> {
        let mut senders = self.cancel_senders.lock().unwrap();
        if let Some(sender) = senders.remove(job_id) {
            let _ = sender.send(true);
        }

        let mut jobs = self.db.get_all_jobs()?;
        if let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) {
            job.status = JobLifecycleStatus::Cancelled;
            job.updated_at = Utc::now().to_rfc3339();
            job.error = Some(DownloadError::new(
                ErrorCategory::Cancelled,
                "Download was cancelled by user.",
                "Cancelled via Queue Manager",
                true,
                vec!["Click Retry to start again"],
                None,
            ));
            self.db.save_job(job)?;
            self.emit_job_event("job_status_changed", job);
        }

        Ok(())
    }

    pub fn pause_job(&self, job_id: &str) -> Result<(), String> {
        let mut senders = self.cancel_senders.lock().unwrap();
        if let Some(sender) = senders.remove(job_id) {
            let _ = sender.send(true);
        }

        let mut jobs = self.db.get_all_jobs()?;
        if let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) {
            job.status = JobLifecycleStatus::Paused;
            job.updated_at = Utc::now().to_rfc3339();
            job.progress.stage = "PAUSED".into();
            job.progress.message = "Download paused".into();
            self.db.save_job(job)?;
            self.emit_job_event("job_status_changed", job);
        }

        Ok(())
    }

    pub async fn resume_job(&self, job_id: &str) -> Result<(), String> {
        let mut jobs = self.db.get_all_jobs()?;
        if let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) {
            job.status = JobLifecycleStatus::Queued;
            job.updated_at = Utc::now().to_rfc3339();
            job.progress.stage = "QUEUED".into();
            job.progress.message = "Resumed: waiting in queue...".into();
            self.db.save_job(job)?;
            self.emit_job_event("job_status_changed", job);
            self.spawn_worker(job.id.clone());
        }

        Ok(())
    }

    pub async fn retry_job(&self, job_id: &str) -> Result<(), String> {
        let mut jobs = self.db.get_all_jobs()?;
        if let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) {
            job.status = JobLifecycleStatus::Queued;
            job.retry_count = 0;
            job.error = None;
            job.updated_at = Utc::now().to_rfc3339();
            job.progress = DownloadProgress::default();
            self.db.save_job(job)?;
            self.emit_job_event("job_status_changed", job);
            self.spawn_worker(job.id.clone());
        }

        Ok(())
    }

    pub async fn retry_all_failed(&self) -> Result<(), String> {
        let jobs = self.db.get_all_jobs()?;
        for job in jobs {
            if job.status == JobLifecycleStatus::Failed || job.status == JobLifecycleStatus::Cancelled {
                self.retry_job(&job.id).await?;
            }
        }
        Ok(())
    }

    pub fn get_stats(&self) -> Result<QueueStats, String> {
        let jobs = self.db.get_all_jobs()?;
        let total_jobs = jobs.len();
        let queued_count = jobs.iter().filter(|j| j.status == JobLifecycleStatus::Queued).count();
        let active_count = jobs.iter().filter(|j| j.status == JobLifecycleStatus::Downloading || j.status == JobLifecycleStatus::Processing || j.status == JobLifecycleStatus::Verifying).count();
        let completed_count = jobs.iter().filter(|j| j.status == JobLifecycleStatus::Completed).count();
        let failed_count = jobs.iter().filter(|j| j.status == JobLifecycleStatus::Failed).count();

        let total_speed: u64 = jobs.iter().map(|j| j.progress.speed_bytes_per_sec).sum();
        let total_downloaded: u64 = jobs.iter().map(|j| j.progress.downloaded_bytes).sum();

        Ok(QueueStats {
            total_jobs,
            queued_count,
            active_count,
            completed_count,
            failed_count,
            overall_speed_bytes_per_sec: total_speed,
            total_downloaded_bytes: total_downloaded,
        })
    }

    fn spawn_worker(&self, job_id: String) {
        let db = Arc::clone(&self.db);
        let engine = Arc::clone(&self.engine);
        let _processor = Arc::clone(&self.processor);
        let validator = Arc::clone(&self.validator);
        let cancel_map = Arc::clone(&self.cancel_senders);
        let sem = Arc::clone(&self.semaphore);
        let app_handle = self.app_handle.clone();

        tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();

            // Load latest job state from DB
            let mut job = match db.get_all_jobs().ok().and_then(|jobs| jobs.into_iter().find(|j| j.id == job_id)) {
                Some(j) => j,
                None => return,
            };

            if job.status != JobLifecycleStatus::Queued {
                return;
            }

            // Create cancellation channel
            let (cancel_tx, cancel_rx) = watch::channel(false);
            {
                let mut map = cancel_map.lock().unwrap();
                map.insert(job_id.clone(), cancel_tx);
            }

            // Transition to DOWNLOADING
            job.status = JobLifecycleStatus::Downloading;
            job.updated_at = Utc::now().to_rfc3339();
            job.progress.stage = "DOWNLOADING".into();
            let _ = db.save_job(&job);
            if let Some(h) = &app_handle {
                let _ = h.emit("job_status_changed", &job);
            }

            // Download stream
            let app_h_progress = app_handle.clone();
            let _db_progress = Arc::clone(&db);
            let job_id_copy = job.id.clone();

            let progress_callback = Box::new(move |p: DownloadProgress| {
                if let Some(h) = &app_h_progress {
                    let _ = h.emit("job_progress", serde_json::json!({
                        "jobId": job_id_copy,
                        "progress": p,
                    }));
                }
            });

            let settings = db.get_settings().unwrap_or_default();
            let download_result = engine.download_stream(
                &job,
                settings.cookie_browser.as_deref(),
                settings.custom_cookies_file.as_deref(),
                progress_callback,
                cancel_rx,
            ).await;

            // Remove cancel sender
            {
                let mut map = cancel_map.lock().unwrap();
                map.remove(&job_id);
            }

            match download_result {
                Ok(output_path) => {
                    // Transition to VERIFYING
                    job.status = JobLifecycleStatus::Verifying;
                    job.final_path = Some(output_path.clone());
                    job.progress.stage = "VERIFYING".into();
                    job.progress.percent = 100.0;
                    job.progress.message = "Verifying downloaded media integrity...".into();
                    let _ = db.save_job(&job);
                    if let Some(h) = &app_handle {
                        let _ = h.emit("job_status_changed", &job);
                    }

                    let file_path = Path::new(&output_path);
                    let verify_res = validator.verify(
                        file_path,
                        &job.container,
                        job.selected_video_format_id.is_some() || job.container != "mp3",
                        true,
                    ).await;

                    match verify_res {
                        Ok(v) if v.is_valid => {
                            // Verification Succeeded!
                            job.status = JobLifecycleStatus::Completed;
                            job.verification = Some(v.clone());
                            job.completed_at = Some(Utc::now().to_rfc3339());
                            job.updated_at = Utc::now().to_rfc3339();
                            job.progress.stage = "COMPLETED".into();
                            job.progress.message = "Media download and verification complete.".into();
                            let _ = db.save_job(&job);

                            // Add to Library
                            let filesize = std::fs::metadata(file_path).map(|m| m.len()).unwrap_or(0);
                            let lib_item = LibraryItem {
                                id: format!("lib_{}", job.id),
                                source_id: job.correlation_id.clone(),
                                title: job.title.clone(),
                                uploader: job.uploader.clone(),
                                source_url: job.url.clone(),
                                duration_secs: job.duration_secs,
                                format_note: Some(job.resolution_label.clone()),
                                container: job.container.clone(),
                                resolution: Some(job.resolution_label.clone()),
                                filesize_bytes: filesize,
                                local_path: output_path.clone(),
                                thumbnail_path: job.thumbnail.clone(),
                                downloaded_at: Utc::now().to_rfc3339(),
                                is_favorite: false,
                                tags: vec!["Downloaded".into()],
                            };
                            let _ = db.save_library_item(&lib_item);

                            if let Some(h) = &app_handle {
                                let _ = h.emit("job_completed", &job);
                                let _ = h.emit("library_updated", ());
                            }
                        }
                        Ok(v) => {
                            // Validation Failed: cleanup corrupted file
                            let _ = std::fs::remove_file(file_path);

                            let err = DownloadError::new(
                                ErrorCategory::ValidationError,
                                "Media verification failed. Corrupted download was automatically cleaned up.",
                                v.failure_reason.clone().unwrap_or_else(|| "Unknown validation failure".into()),
                                true,
                                vec!["Retry download with automatic fallback enabled"],
                                None,
                            );

                            Self::handle_job_failure(&db, &app_handle, &mut job, err).await;
                        }
                        Err(e) => {
                            Self::handle_job_failure(&db, &app_handle, &mut job, e).await;
                        }
                    }
                }
                Err(err) => {
                    Self::handle_job_failure(&db, &app_handle, &mut job, err).await;
                }
            }
        });
    }

    async fn handle_job_failure(
        db: &Arc<Database>,
        app_handle: &Option<AppHandle>,
        job: &mut DownloadJob,
        err: DownloadError,
    ) {
        if err.category == ErrorCategory::Cancelled {
            job.status = JobLifecycleStatus::Cancelled;
            job.error = Some(err);
            job.updated_at = Utc::now().to_rfc3339();
            let _ = db.save_job(job);
            if let Some(h) = app_handle {
                let _ = h.emit("job_status_changed", job as &DownloadJob);
            }
            return;
        }

        job.status = JobLifecycleStatus::Failed;
        job.error = Some(err.clone());
        job.updated_at = Utc::now().to_rfc3339();
        job.progress.stage = "FAILED".into();
        job.progress.message = err.user_message.clone();
        let _ = db.save_job(job);

        let log = LogEntry {
            timestamp: Utc::now().to_rfc3339(),
            level: "ERROR".into(),
            correlation_id: Some(job.correlation_id.clone()),
            message: format!("Job failed: {}", err.user_message),
            technical_details: Some(err.technical_message.clone()),
        };
        let _ = db.add_log(&log);

        if let Some(h) = app_handle {
            let _ = h.emit("job_status_changed", job as &DownloadJob);
            let _ = h.emit("job_failed", job as &DownloadJob);
        }
    }

    fn emit_job_event<T: serde::Serialize>(&self, event_name: &str, payload: &T) {
        if let Some(h) = &self.app_handle {
            let _ = h.emit(event_name, payload);
        }
    }
}
