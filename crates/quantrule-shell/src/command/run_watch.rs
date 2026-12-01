//! Poll one run until a terminal state.
//!
//! The handler owns the client-side interval and timeout; the run state and
//! stage states come from `run.status`. It prints only observed changes and
//! never estimates a percentage or a remaining time.

use std::io::Write;
use std::thread;
use std::time::{Duration, Instant};

use quantrule_api::RunDetail;

use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

/// Watch one run until it is terminal or the timeout expires.
pub(crate) fn run_watch(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    interval: u64,
    timeout: u64,
) -> Result<(), RunError> {
    let path = format!("/runs/{}", crate::client::encode(run_id));
    let start = Instant::now();
    let mut previous: Option<RunDetail> = None;
    loop {
        let response = client.get(&path)?;
        let detail: RunDetail = serde_json::from_slice(&response.body)
            .map_err(|error| RunError::decode(&path, error))?;
        if globals.json {
            if previous.as_ref() != Some(&detail) {
                let line = serde_json::to_string(&detail)
                    .map_err(|error| RunError::decode("the local JSON view", error))?;
                writeln!(stdout, "{line}").map_err(RunError::Output)?;
            }
        } else {
            for line in output::run_watch_lines(previous.as_ref(), &detail) {
                writeln!(stdout, "{line}").map_err(RunError::Output)?;
            }
        }
        if detail.status.is_terminal() {
            return Ok(());
        }
        if start.elapsed() >= Duration::from_secs(timeout) {
            return Err(RunError::Timeout(format!(
                "run watch timed out after {timeout}s without a terminal state; the last observed status was {}",
                detail.status.as_str()
            )));
        }
        previous = Some(detail);
        thread::sleep(Duration::from_secs(interval));
    }
}
