//! Terminal, retry, and dead-letter failure transitions.
//!
//! A client failure is terminal when a retry cannot improve it; otherwise it
//! holds the delivery for the retry delay. The retry budget is the only path to
//! a dead letter, and every terminal transition removes the attempt's run
//! manifest before it publishes the failed notification.

use quantrule_api::{RunState, StageName};
use quantrule_runtime::client::ClientError;
use quantrule_runtime::queue::{ROUTING_DEAD, ROUTING_FAILED};

use crate::backtest::retry::{self, RetryDecision};

use super::artifacts::{failed_stages, publish, remove_run_manifest};
use super::{ProcessOutcome, WorkerError, WorkerServices, terminal};

pub(super) async fn client_failure(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    error: &ClientError,
    attempts: u32,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    if terminal(error) {
        fail(services, run_id, term, &error.to_string(), stage).await
    } else {
        retry_or_exhaust(services, run_id, term, &error.to_string(), attempts, stage).await
    }
}

pub(super) async fn retry_or_exhaust(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    message: &str,
    attempts: u32,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    match retry::decide(attempts) {
        RetryDecision::Retry(delay) => Ok(ProcessOutcome::Retry { delay, term }),
        RetryDecision::DeadLetter => {
            exhaust(services, run_id, term, message, attempts, stage).await
        }
    }
}

pub(super) async fn exhaust(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    message: &str,
    _attempts: u32,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    let record = services
        .evidence
        .failed(
            run_id.to_owned(),
            term,
            message.to_owned(),
            failed_stages(stage),
        )
        .await
        .map_err(|error| WorkerError(error.to_string()))?;
    if record.status != RunState::Failed || record.lease_term != term {
        return Ok(ProcessOutcome::Skipped);
    }
    remove_run_manifest(&services.objects, run_id, term).await;
    publish(&services.queue, ROUTING_DEAD, run_id).await?;
    Ok(ProcessOutcome::Exhausted)
}

pub(super) async fn fail(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    message: &str,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    let record = services
        .evidence
        .failed(
            run_id.to_owned(),
            term,
            message.to_owned(),
            failed_stages(stage),
        )
        .await
        .map_err(|error| WorkerError(error.to_string()))?;
    if record.status != RunState::Failed || record.lease_term != term {
        return Ok(ProcessOutcome::Skipped);
    }
    remove_run_manifest(&services.objects, run_id, term).await;
    publish(&services.queue, ROUTING_FAILED, run_id).await?;
    Ok(ProcessOutcome::Failed)
}
