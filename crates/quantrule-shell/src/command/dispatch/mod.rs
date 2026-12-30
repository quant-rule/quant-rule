//! The command boundary: one executor, one gateway call per command.
//!
//! The dispatcher owns the error-to-exit-code policy and the per-command path.
//! It holds no domain logic: it builds one request, decodes the contract type,
//! and hands the value to the renderer.

use std::io::Write;

use self::history::{history_archive, history_erase, history_list};
mod zip;
use self::run::{run_analysis, run_charts};
use self::version::{operations, version};
use super::artifact_commands::{
    pack_create, pack_fetch, pack_freeze, pack_list, pack_retire, pack_show, pack_validate,
    run_lineage, signal_create, signal_fetch, signal_list, signal_show,
};
use super::auth_commands::{
    account_notify, account_show, auth_login, auth_logout, auth_session_list, auth_session_revoke,
    auth_status, auth_token_create, auth_token_list, auth_token_revoke, auth_verify, auth_whoami,
};
use super::completion::run_completion;
use super::document_export::{research_export_pdf, run_export_pdf, simulation_export_pdf};
use super::email_commands::{
    research_email, research_email_preview, run_email_preview, simulation_email,
    simulation_email_preview,
};
use super::generated;
use super::help::run_help;
use super::model_commands::{model_elpm, model_selection, models};
use super::overview_commands::overview;
use super::programme_commands::programme;
use super::research_commands::{
    baseline_list, baseline_show, invalidation_list, research_compare, research_create,
    research_decide, research_list, research_show, research_submit, research_validate,
};
use super::run_export::run_export;
use super::run_watch::run_watch;
use super::stage_commands::{
    stage_cancel, stage_delete, stage_events_command, stage_explain, stage_fetch, stage_list,
    stage_run_model, stage_run_portfolio, stage_run_strategy, stage_show,
};
use super::types::{Command, GlobalOptions, Invocation};
use crate::error::RunError;
use crate::session::Session;

/// Execute one invocation and return the process exit code.
///
/// The interactive loop ignores the code and keeps the session open; the
/// non-interactive entry point returns it. A failure is written once to stderr.
pub(crate) fn execute(
    invocation: Invocation,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> i32 {
    if invocation.globals.plain
        && !invocation.globals.json
        && !writes_raw_pdf_stdout(&invocation.globals, &invocation.command)
    {
        let mut writer = crate::output::AsciiWriter::new(stdout);
        execute_inner(invocation, &mut writer, stderr)
    } else {
        execute_inner(invocation, stdout, stderr)
    }
}

fn execute_inner<W: Write>(invocation: Invocation, stdout: &mut W, stderr: &mut dyn Write) -> i32 {
    let Invocation {
        globals,
        name,
        command,
    } = invocation;
    // `help` and `quit` are local: a missing or malformed token must not stop
    // the operator from reading the command map.
    let result = match &command {
        Command::Help(topic) => run_help(topic, globals.json, stdout),
        Command::Completion { shell } => run_completion(shell, globals.json, stdout),
        Command::Quit => Ok(()),
        _ => {
            let session = if is_auth_recovery(&command) {
                Session::for_auth_recovery(&globals)
            } else {
                Session::new(&globals)
            };
            match session {
                Ok(session) => run(&session, &globals, name, command, stdout),
                Err(error) => Err(error),
            }
        }
    };
    match result {
        Ok(()) => 0,
        Err(error) => {
            let _ = writeln!(stderr, "error: {error}");
            if let Some(remedy) = error.remedy() {
                let _ = writeln!(stderr, "next: {remedy}");
            }
            1
        }
    }
}

/// Account commands that must remain available when the stored session is
/// malformed so the operator can replace or clear it through the CLI.
fn is_auth_recovery(command: &Command) -> bool {
    matches!(
        command,
        Command::AuthStatus
            | Command::AuthLogin { .. }
            | Command::AuthVerify { .. }
            | Command::AuthLogout
    )
}

/// Whether a raw document payload is streamed directly to stdout rather than
/// human text that `--plain` may transliterate.
fn writes_raw_pdf_stdout(globals: &GlobalOptions, command: &Command) -> bool {
    !globals.json
        && matches!(
            command,
            Command::RunExport {
                format,
                out: None,
                ..
            } if format == "pdf"
        )
        || (!globals.json && matches!(command, Command::SimulationChart { stdout: true, .. }))
}

fn run(
    session: &Session,
    globals: &GlobalOptions,
    name: &str,
    command: Command,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let client = session.client()?;
    let family = generated::command(name).map_or("Shell", |command| command.family);
    let decorated = !globals.json
        && !matches!(&command, Command::SimulationChart { .. })
        && !writes_raw_pdf_stdout(globals, &command);
    let owns_footer = matches!(
        &command,
        Command::RunAnalysis { .. } | Command::RunCharts { .. } | Command::AuthWhoami
    );
    if decorated {
        crate::output::header(
            stdout,
            family,
            name,
            &session.profile()?.to_string(),
            globals.color,
        )
        .map_err(RunError::Output)?;
    }
    let result = match command {
        Command::Programme => programme(&client, globals, stdout),
        Command::Models => models(&client, globals, stdout),
        Command::ModelSelection { config_id } => {
            model_selection(&client, globals, stdout, &config_id)
        }
        Command::ModelElpm {
            data_version,
            config_id,
            timeframe,
            bar,
        } => model_elpm(
            &client,
            globals,
            stdout,
            &data_version,
            &config_id,
            &timeframe,
            bar,
        ),
        Command::Overview => overview(&client, globals, stdout),
        Command::Health => health(&client, globals, stdout),
        Command::Version => version(&client, globals, stdout),
        Command::AuthStatus => auth_status(&client, globals, stdout),
        Command::AuthLogin { email } => auth_login(session, &client, globals, stdout, &email),
        Command::AuthVerify { code } => auth_verify(session, &client, globals, stdout, &code),
        Command::AuthLogout => auth_logout(session, &client, globals, stdout),
        Command::AuthWhoami => auth_whoami(session, &client, globals, stdout),
        Command::AuthSessionList => auth_session_list(&client, globals, stdout),
        Command::AuthSessionRevoke { session_id } => {
            auth_session_revoke(&client, globals, stdout, &session_id)
        }
        Command::AuthTokenCreate {
            name,
            expires_in_days,
        } => auth_token_create(&client, globals, stdout, &name, expires_in_days),
        Command::AuthTokenList => auth_token_list(&client, globals, stdout),
        Command::AuthTokenRevoke { session_id } => {
            auth_token_revoke(&client, globals, stdout, &session_id)
        }
        Command::AccountShow => account_show(&client, globals, stdout),
        Command::AccountNotify {
            run_succeeded,
            run_failed,
            research_decided,
        } => account_notify(
            &client,
            globals,
            stdout,
            run_succeeded,
            run_failed,
            research_decided,
        ),
        Command::Operations => operations(&client, globals, stdout),
        Command::DatasetList => dataset_list(&client, globals, stdout),
        Command::DatasetShow { data_version } => {
            dataset_show(&client, globals, stdout, &data_version)
        }
        Command::DatasetUpload {
            path,
            name,
            tolerant,
        } => dataset_upload(&client, globals, stdout, &path, name.as_deref(), tolerant),
        Command::ConfigList => config_list(&client, globals, stdout),
        Command::ConfigShow { config_id } => config_show(&client, globals, stdout, &config_id),
        Command::ConfigInspect { config_id } => {
            config_inspect(&client, globals, stdout, &config_id)
        }
        Command::ConfigUpload { directory, name } => {
            config_upload(&client, globals, stdout, &directory, name.as_deref())
        }
        Command::RunSubmit {
            data_version,
            config_id,
            model_artifact_id,
        } => run_submit(
            &client,
            globals,
            stdout,
            &data_version,
            &config_id,
            model_artifact_id.as_deref(),
        ),
        Command::RunStatus { run_id } => run_status(&client, globals, stdout, &run_id),
        Command::RunWatch {
            run_id,
            interval,
            timeout,
        } => run_watch(&client, globals, stdout, &run_id, interval, timeout),
        Command::RunExport {
            run_id,
            format,
            out,
        } => {
            if format == "pdf" {
                run_export_pdf(&client, globals, stdout, &run_id, out.as_deref())
            } else {
                run_export(&client, globals, stdout, &run_id, &format, out.as_deref())
            }
        }
        Command::RunAnnotate { run_id, note, tags } => {
            run_annotate(&client, globals, stdout, &run_id, note.as_deref(), &tags)
        }
        Command::RunAnnotations { run_id } => run_annotations(&client, globals, stdout, &run_id),
        Command::RunReport { run_id } => run_report(&client, globals, stdout, &run_id),
        Command::RunAnalysis { run_id, section } => run_analysis(
            &client,
            globals,
            stdout,
            &run_id,
            section.as_deref(),
            &session.profile()?.to_string(),
        ),
        Command::RunCharts { run_id, directory } => run_charts(
            &client,
            globals,
            stdout,
            &run_id,
            &directory,
            &session.profile()?.to_string(),
        ),
        Command::RunEmail { run_id } => run_email(&client, globals, stdout, &run_id),
        Command::RunEmailPreview { run_id } => run_email_preview(&client, globals, stdout, &run_id),
        Command::RunTrades { run_id, limit } => {
            run_trades(&client, globals, stdout, &run_id, limit)
        }
        Command::RunEquity { run_id } => run_equity(&client, globals, stdout, &run_id),
        Command::RunCompare {
            candidate_run_id,
            baseline_run_id,
        } => run_compare(
            &client,
            globals,
            stdout,
            &candidate_run_id,
            &baseline_run_id,
        ),
        Command::RunList { status, limit } => run_list(&client, globals, stdout, status, limit),
        Command::RunFetch { run_id, directory } => {
            run_fetch(&client, globals, stdout, &run_id, &directory)
        }
        Command::RunCancel { run_id } => run_cancel(&client, globals, stdout, &run_id),
        Command::RunLineage { run_id } => run_lineage(&client, globals, stdout, &run_id),
        Command::StageRunModel {
            data_version,
            config_id,
        } => stage_run_model(&client, globals, stdout, &data_version, &config_id),
        Command::StageRunStrategy {
            model_artifact_id,
            config_id,
        } => stage_run_strategy(&client, globals, stdout, &model_artifact_id, &config_id),
        Command::StageRunPortfolio {
            decisions_artifact_id,
            config_id,
        } => stage_run_portfolio(&client, globals, stdout, &decisions_artifact_id, &config_id),
        Command::StageExplain { stage_run_id, bar } => {
            stage_explain(&client, globals, stdout, &stage_run_id, bar)
        }
        Command::StageList {
            kind,
            status,
            limit,
        } => stage_list(&client, globals, stdout, kind, status, limit),
        Command::StageShow { stage_run_id } => stage_show(&client, globals, stdout, &stage_run_id),
        Command::StageEvents {
            stage_run_id,
            timeframe,
        } => stage_events_command(&client, globals, stdout, &stage_run_id, &timeframe),
        Command::StageFetch {
            stage_run_id,
            directory,
        } => stage_fetch(&client, globals, stdout, &stage_run_id, &directory),
        Command::StageCancel { stage_run_id } => {
            stage_cancel(&client, globals, stdout, &stage_run_id)
        }
        Command::StageDelete { stage_run_id } => {
            stage_delete(&client, globals, stdout, &stage_run_id)
        }
        Command::ResearchCreate {
            tier,
            hypothesis,
            partition,
            data_version,
            config_id,
            criteria_id,
            green_criteria,
            baseline,
            code_commit,
            seed,
            analytics,
            confirm_holdout,
        } => research_create(
            &client,
            globals,
            stdout,
            tier,
            &hypothesis,
            partition,
            &data_version,
            &config_id,
            criteria_id.as_deref(),
            &green_criteria,
            baseline.as_deref(),
            &code_commit,
            seed,
            analytics,
            confirm_holdout,
        ),
        Command::ResearchValidate {
            tier,
            hypothesis,
            partition,
            data_version,
            config_id,
            criteria_id,
            green_criteria,
            baseline,
            code_commit,
            seed,
            analytics,
            confirm_holdout,
        } => research_validate(
            &client,
            globals,
            stdout,
            tier,
            &hypothesis,
            partition,
            &data_version,
            &config_id,
            criteria_id.as_deref(),
            &green_criteria,
            baseline.as_deref(),
            &code_commit,
            seed,
            analytics,
            confirm_holdout,
        ),
        Command::ResearchSubmit { improvement_id } => {
            research_submit(&client, globals, stdout, &improvement_id)
        }
        Command::ResearchList { tier, state, limit } => {
            research_list(&client, globals, stdout, tier, state, limit)
        }
        Command::ResearchShow { improvement_id } => {
            research_show(&client, globals, stdout, &improvement_id)
        }
        Command::ResearchCompare {
            improvement_id,
            baseline,
        } => research_compare(
            &client,
            globals,
            stdout,
            &improvement_id,
            baseline.as_deref(),
        ),
        Command::ResearchExport {
            improvement_id,
            baseline,
            out,
        } => research_export_pdf(
            &client,
            globals,
            stdout,
            &improvement_id,
            baseline.as_deref(),
            &out,
        ),
        Command::ResearchEmail {
            improvement_id,
            baseline,
        } => research_email(
            &client,
            globals,
            stdout,
            &improvement_id,
            baseline.as_deref(),
        ),
        Command::ResearchEmailPreview {
            improvement_id,
            baseline,
        } => research_email_preview(
            &client,
            globals,
            stdout,
            &improvement_id,
            baseline.as_deref(),
        ),
        Command::ResearchDecide {
            improvement_id,
            decision,
            note,
            confirm_consequence,
        } => research_decide(
            &client,
            globals,
            stdout,
            &improvement_id,
            decision,
            &note,
            confirm_consequence,
        ),
        Command::BaselineList => baseline_list(&client, globals, stdout),
        Command::BaselineShow { tier } => baseline_show(&client, globals, stdout, tier),
        Command::InvalidationList => invalidation_list(&client, globals, stdout),
        Command::InspectCandles { data_version } => {
            inspect_candles(&client, globals, stdout, &data_version)
        }
        Command::InspectTimeframes { data_version } => {
            inspect_timeframes(&client, globals, stdout, &data_version)
        }
        Command::InspectCoverage { data_version } => {
            inspect_coverage(&client, globals, stdout, &data_version)
        }
        Command::InspectEvents {
            data_version,
            timeframe,
        } => inspect_events(&client, globals, stdout, &data_version, &timeframe),
        Command::HistoryList {
            kind,
            include_archived,
            limit,
        } => history_list(&client, globals, stdout, kind, include_archived, limit),
        Command::HistoryArchive { kind, id, dry_run } => {
            history_archive(&client, globals, stdout, kind, &id, dry_run)
        }
        Command::HistoryErase {
            kind,
            id,
            confirm,
            dry_run,
        } => history_erase(&client, globals, stdout, kind, &id, &confirm, dry_run),
        Command::Verify { run_id } => verify(&client, globals, stdout, &run_id),
        Command::ProfileList => profile_list(session, &client, globals, stdout),
        Command::ProfileCreate { name, id } => {
            profile_create(&client, globals, stdout, &name, id.as_deref())
        }
        Command::ProfileUse { profile_id } => {
            if globals.profile.is_some() {
                return Err(RunError::Usage(String::from(
                    "profile use cannot run with --profile; the flag is a one-off selection",
                )));
            }
            profile_use(session, &client, globals, stdout, &profile_id)
        }
        Command::SimulationList { status, limit } => {
            simulation_list(&client, globals, stdout, status, limit)
        }
        Command::SimulationCreate {
            premise,
            bundle,
            inputs,
            seed,
            criteria,
        } => simulation_create(
            &client,
            globals,
            stdout,
            &SimulationInput {
                premise: &premise,
                bundle: &bundle,
                inputs: &inputs,
                seed,
                criteria: &criteria,
            },
        ),
        Command::SimulationShow { sim_id } => simulation_show(&client, globals, stdout, &sim_id),
        Command::SimulationWindows { sim_id } => {
            simulation_windows(&client, globals, stdout, &sim_id)
        }
        Command::SimulationSeries {
            sim_id,
            chart,
            candles,
            context_bars,
        } => simulation_series(
            &client,
            globals,
            stdout,
            &sim_id,
            chart,
            candles,
            context_bars,
        ),
        Command::SimulationChart {
            sim_id,
            chart,
            candles,
            context_bars,
            origin,
            out,
            stdout: to_stdout,
        } => simulation_chart(
            &client,
            globals,
            stdout,
            &SimulationChartInput {
                sim_id: &sim_id,
                chart,
                candles,
                context_bars,
                origin: origin.as_deref(),
                out: out.as_deref(),
                stdout: to_stdout,
            },
        ),
        Command::SimulationMeta { sim_id, origin } => {
            simulation_meta(&client, globals, stdout, &sim_id, origin.as_deref())
        }
        Command::SimulationUnmark { sim_id, mark_id } => {
            simulation_unmark(&client, globals, stdout, &sim_id, &mark_id)
        }
        Command::SimulationMark {
            sim_id,
            chart,
            bar,
            action,
            quality,
            side,
            note,
        } => simulation_mark(
            &client,
            globals,
            stdout,
            &MarkInput {
                sim_id: &sim_id,
                chart: &chart,
                bar,
                action,
                quality,
                side,
                note: &note,
            },
        ),
        Command::SimulationMarks { sim_id, origin } => {
            simulation_marks(&client, globals, stdout, &sim_id, origin)
        }
        Command::SimulationReview { sim_id } => {
            simulation_review(&client, globals, stdout, &sim_id)
        }
        Command::SimulationExport { sim_id, out } => {
            simulation_export_pdf(&client, globals, stdout, &sim_id, &out)
        }
        Command::SimulationEmail { sim_id } => simulation_email(&client, globals, stdout, &sim_id),
        Command::SimulationEmailPreview { sim_id } => {
            simulation_email_preview(&client, globals, stdout, &sim_id)
        }
        Command::SimulationOracle { sim_id } => {
            simulation_oracle(&client, globals, stdout, &sim_id)
        }
        Command::SimulationCheck { sim_id } => simulation_check(&client, globals, stdout, &sim_id),
        Command::SimulationExitLab {
            sim_id,
            horizon_bars,
            target_atr,
            stop_atr,
            partial_atr,
            cost_bps,
        } => simulation_exit_lab(
            &client,
            globals,
            stdout,
            &sim_id,
            &ExitLabOptions {
                horizon_bars,
                target_atr,
                stop_atr,
                partial_atr,
                cost_bps,
            },
        ),
        Command::SimulationCheckShow { sim_id } => {
            simulation_check_show(&client, globals, stdout, &sim_id)
        }
        Command::SimulationDecide {
            sim_id,
            decision,
            note,
        } => simulation_decide(&client, globals, stdout, &sim_id, &decision, &note),
        Command::PackCreate { path } => pack_create(&client, globals, stdout, &path),
        Command::PackList { kind, state } => pack_list(&client, globals, stdout, kind, state),
        Command::PackShow { pack_id } => pack_show(&client, globals, stdout, &pack_id),
        Command::PackValidate { pack_id } => pack_validate(&client, globals, stdout, &pack_id),
        Command::PackFreeze { pack_id } => pack_freeze(&client, globals, stdout, &pack_id),
        Command::PackRetire { pack_id } => pack_retire(&client, globals, stdout, &pack_id),
        Command::PackFetch { pack_id, file } => {
            pack_fetch(&client, globals, stdout, &pack_id, &file)
        }
        Command::SignalCreate {
            model_artifact_id,
            data_version,
            config_id,
            strategy_pack_id,
        } => signal_create(
            &client,
            globals,
            stdout,
            &model_artifact_id,
            &data_version,
            &config_id,
            &strategy_pack_id,
        ),
        Command::SignalList { limit } => signal_list(&client, globals, stdout, limit),
        Command::SignalShow { signal_id } => signal_show(&client, globals, stdout, &signal_id),
        Command::SignalFetch { signal_id, file } => {
            signal_fetch(&client, globals, stdout, &signal_id, &file)
        }
        Command::Completion { .. } | Command::Help(_) | Command::Quit => Ok(()),
    };
    if result.is_ok() && decorated && !owns_footer {
        crate::output::footer(stdout, name, globals.color).map_err(RunError::Output)?;
    }
    result
}

/// Decode one contract type from a response body.
///
/// A macro is used because the shell's dependency set does not name `serde`
/// directly; the concrete type is enough for `serde_json`.
macro_rules! decode_json {
    ($ty:ty, $response:expr, $path:expr) => {
        serde_json::from_slice::<$ty>(&$response.body)
            .map_err(|error| RunError::decode($path, error))?
    };
}

/// Build the JSON view of a typed response for `--json`.
macro_rules! json_view {
    ($value:expr) => {
        serde_json::to_value($value)
            .map_err(|error| RunError::decode("the local JSON view", error))?
    };
}

mod config;
mod dataset;
mod health;
mod history;
mod inspect;
mod path;
mod profile;
mod run;
mod simulation;
mod verify;
mod version;

use self::config::{config_inspect, config_list, config_show, config_upload};
use self::dataset::{dataset_list, dataset_show, dataset_upload};
use self::health::health;
use self::inspect::{inspect_candles, inspect_coverage, inspect_events, inspect_timeframes};
use self::profile::{profile_create, profile_list, profile_use};
use self::run::{
    run_annotate, run_annotations, run_cancel, run_compare, run_email, run_equity, run_fetch,
    run_list, run_report, run_status, run_submit, run_trades,
};
use self::simulation::{
    ExitLabOptions, MarkInput, SimulationChartInput, SimulationInput, simulation_chart,
    simulation_check, simulation_check_show, simulation_create, simulation_decide,
    simulation_exit_lab, simulation_list, simulation_mark, simulation_marks, simulation_meta,
    simulation_oracle, simulation_review, simulation_series, simulation_show, simulation_unmark,
    simulation_windows,
};
use self::verify::verify;
