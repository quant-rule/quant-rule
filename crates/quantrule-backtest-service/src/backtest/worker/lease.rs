//! The run claim lease and the stop check.
//!
//! The lease is renewed from a control-plane task. A heartbeat that evidence
//! rejects as stale sets `lost`, so the worker stops before its next CAS or
//! lifecycle write. The guard aborts the heartbeat when the attempt returns.

use std::sync::Arc;
use std::time::Duration;

use quantrule_api::RunState;
use quantrule_runtime::client::{ClientError, EvidenceClient};

use super::{WorkerError, WorkerServices};

/// A run's claim lease, renewed from a control-plane task.
///
/// The guard aborts the heartbeat when the attempt returns. A heartbeat that
/// evidence rejects as stale sets `lost`, so the worker stops before its next
/// CAS or lifecycle write.
pub(super) struct LeaseHeartbeat {
    handle: tokio::task::JoinHandle<()>,
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl LeaseHeartbeat {
    pub(super) fn start(
        evidence: Arc<dyn EvidenceClient>,
        run_id: &str,
        holder: &str,
        term: u64,
    ) -> Self {
        let lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&lost);
        let run_id = run_id.to_owned();
        let holder = holder.to_owned();
        let handle = tokio::spawn(async move {
            let interval = Duration::from_secs(quantrule_service_api::RUN_LEASE_RENEW_SECONDS);
            loop {
                tokio::time::sleep(interval).await;
                match evidence
                    .heartbeat(run_id.clone(), holder.clone(), term)
                    .await
                {
                    Ok(_) => {}
                    Err(ClientError::Status { status: 409, .. }) => {
                        flag.store(true, std::sync::atomic::Ordering::SeqCst);
                        break;
                    }
                    Err(error) => {
                        tracing::warn!(run_id = %run_id, %error, "the run lease heartbeat will retry");
                    }
                }
            }
        });
        Self { handle, lost }
    }

    fn lost(&self) -> bool {
        self.lost.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Drop for LeaseHeartbeat {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

/// Whether the worker must stop: the lease was lost, or the run was cancelled.
pub(super) async fn stopped(
    lease: &LeaseHeartbeat,
    services: &WorkerServices,
    run_id: &str,
) -> Result<bool, WorkerError> {
    if lease.lost() {
        return Ok(true);
    }
    Ok(services
        .evidence
        .get_run(run_id.to_owned())
        .await
        .map_err(|error| WorkerError(error.to_string()))?
        .is_none_or(|record| record.status == RunState::Cancelled))
}
