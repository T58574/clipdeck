use serde::{Deserialize, Serialize};
use super::models::{DownloadJob, DownloadProgress, LogEntry, QueueStats, SystemDiagnostic};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum AppEvent {
    JobProgress { job_id: String, progress: DownloadProgress },
    JobStatusChanged { job_id: String, job: DownloadJob },
    JobCompleted { job_id: String, job: DownloadJob },
    JobFailed { job_id: String, job: DownloadJob },
    QueueUpdated { stats: QueueStats },
    DiagnosticCompleted { diagnostic: SystemDiagnostic },
    LogMessage { log: LogEntry },
}
