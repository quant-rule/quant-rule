//! The shell command reference.
//!
//! `help`, `help <command>`, and `help all` render from [`COMMANDS`], so the
//! short map, one contract, and the complete reference cannot drift. Every
//! entry names one gateway operation; the shell has no local stage.

mod topics;

use std::io::Write;

use topics::{render_glossary, render_workflows};

use super::types::HelpTopic;
use crate::error::RunError;

/// One command contract.
struct CommandHelp {
    /// The command name, including a two-word family prefix when needed.
    name: &'static str,
    /// The full usage line.
    usage: &'static str,
    /// One line describing the command.
    summary: &'static str,
    /// The shape of the command's output.
    output: &'static str,
    /// Short contract notes: caps, errors, and boundaries.
    notes: &'static [&'static str],
}

/// The command set.
const COMMANDS: &[CommandHelp] = &[
    CommandHelp {
        name: "health",
        usage: "health",
        summary: "Read the gateway's health report.",
        output: "api version, aggregate state, queue depth, worker count, image digest, and one line per service",
        notes: &[
            "The gateway is the only health authority.",
            "A degraded service keeps the stack reachable; a down service does not.",
        ],
    },
    CommandHelp {
        name: "dataset list",
        usage: "dataset list",
        summary: "List the datasets in the active profile.",
        output: "one line per dataset: data_version, name, candles, first_bar, last_bar, bytes",
        notes: &["Rows are sorted by data_version."],
    },
    CommandHelp {
        name: "dataset show",
        usage: "dataset show <data_version>",
        summary: "Read one dataset record, including its stored object identity.",
        output: "data_version, name, coverage, bytes, object_key, sha256, quality, created_at",
        notes: &["A tolerant upload also prints its quality report and skipped rows."],
    },
    CommandHelp {
        name: "dataset upload",
        usage: "dataset upload <csv-path> [--name <name>] [--tolerant]",
        summary: "Upload one CSV and print the record the gateway created or reused.",
        output: "the dataset record, with data_version, coverage, and quality",
        notes: &[
            "The file body is the request; the gateway owns the limit and the hash.",
            "--tolerant uses the tolerant ingest and prints the quality report.",
            "An identical upload returns the existing record.",
        ],
    },
    CommandHelp {
        name: "config list",
        usage: "config list",
        summary: "List the run configurations in the active profile.",
        output: "one line per config: config_id, name, origin, validity, hash",
        notes: &["The list merges the read-only repository mount with uploaded configs."],
    },
    CommandHelp {
        name: "config show",
        usage: "config show <config_id>",
        summary: "Read one configuration summary and its validation state.",
        output: "config_id, name, origin, valid, message, config_hash",
        notes: &["An invalid config prints its parser message and no hash."],
    },
    CommandHelp {
        name: "run submit",
        usage: "run submit <data_version> <config_id> [--model-artifact <id>]",
        summary: "Submit a run and print its id and initial state.",
        output: "run_id, status, created",
        notes: &[
            "The gateway validates the dataset and config before accepting the run.",
            "`--model-artifact` reuses a frozen model stage artifact; strategy, execution, and portfolio are recomputed.",
            "A duplicate submission returns the existing run with created=false.",
        ],
    },
    CommandHelp {
        name: "run status",
        usage: "run status <run_id>",
        summary: "Read one run's stages, provenance, artifacts, and digest.",
        output: "run identity, optional frozen model artifact reference, stage lines, artifact lines, canonical digest, error",
        notes: &["A failed run prints its error line and no digest."],
    },
    CommandHelp {
        name: "run list",
        usage: "run list [--status <state>] [--limit <n>]",
        summary: "List runs in the active profile.",
        output: "one line per run: run_id, status, config, data_version, submitted_at, elapsed",
        notes: &["--status accepts queued, running, succeeded, failed, or cancelled."],
    },
    CommandHelp {
        name: "run fetch",
        usage: "run fetch <run_id> <directory>",
        summary: "Download every artifact of a run into a local directory.",
        output: "the run id, the target directory, and one line per artifact",
        notes: &[
            "The artifact name is relative to the bundle root; a traversal name is refused.",
            "The directory is created when it does not exist.",
        ],
    },
    CommandHelp {
        name: "run cancel",
        usage: "run cancel <run_id>",
        summary: "Cancel a queued or running run and print its new state.",
        output: "the run detail after the transition",
        notes: &["Cancelling a terminal run is refused with run.conflict."],
    },
    CommandHelp {
        name: "stage run model",
        usage: "stage run model <data_version> <config_id>",
        summary: "Submit a diagnostic model stage run.",
        output: "stage_run_id, state, created",
        notes: &[
            "The model artifact is diagnostic: it is never evidence and has no canonical digest.",
            "A duplicate submission returns the existing stage with created=false.",
        ],
    },
    CommandHelp {
        name: "stage run strategy",
        usage: "stage run strategy <model_artifact_id> <config_id>",
        summary: "Submit a diagnostic strategy stage over a frozen model artifact.",
        output: "stage_run_id, state, created",
        notes: &[
            "The strategy simulates its own position; the coupled run supplies the position execution actually holds.",
            "A standalone decision sequence can differ from the coupled run because it has no execution feedback.",
            "The decisions bundle is diagnostic and carries no fills, cash, P&L, or canonical digest.",
        ],
    },
    CommandHelp {
        name: "stage run portfolio",
        usage: "stage run portfolio <decisions_artifact_id> <config_id>",
        summary: "Submit a diagnostic portfolio stage over a frozen decisions artifact.",
        output: "stage_run_id, state, created",
        notes: &[
            "The stage replays execution fills through portfolio accounting; it does not decide a signal.",
            "The execution and portfolio bundles are diagnostic and carry no canonical digest.",
            "The stage artifact is never a backtest input or a baseline.",
            "`stage show` lists the artifacts; use `stage fetch` to read portfolio/metrics.json and its exposure.",
        ],
    },
    CommandHelp {
        name: "stage explain",
        usage: "stage explain <stage_run_id> --bar <n>",
        summary: "Read one published strategy decision record.",
        output: "decision, side, reason, position before/after, and the published evidence fields",
        notes: &[
            "The shell selects the record with matching bar_index; it never recomputes the decision.",
            "--json prints the selected decision record.",
        ],
    },
    CommandHelp {
        name: "stage list",
        usage: "stage list [--kind model|strategy|portfolio] [--status <state>] [--limit <n>]",
        summary: "List diagnostic stage runs in the active profile.",
        output: "one line per stage: stage_run_id, kind, state, config, submitted_at, artifact",
        notes: &["Rows are newest first, then by stage_run_id."],
    },
    CommandHelp {
        name: "stage show",
        usage: "stage show <stage_run_id>",
        summary: "Read one diagnostic stage run and its artifact files.",
        output: "identity, state, owner, config, input, provenance, attempts, error, artifact files",
        notes: &["A stage detail always carries evidence=false."],
    },
    CommandHelp {
        name: "stage events",
        usage: "stage events <stage_run_id> --timeframe <tf>",
        summary: "Read the model event batch for one timeframe.",
        output: "the event table for the timeframe and one coverage line per report timeframe",
        notes: &[
            "The shell reads events.csv and report.json; it computes no model value.",
            "--json prints one deterministic JSON value.",
        ],
    },
    CommandHelp {
        name: "stage fetch",
        usage: "stage fetch <stage_run_id> <directory>",
        summary: "Download every artifact of a stage into a local directory.",
        output: "the stage id, the target directory, and one line per artifact",
        notes: &[
            "Every artifact is checked against its recorded size and SHA-256.",
            "A traversal name is refused.",
        ],
    },
    CommandHelp {
        name: "stage cancel",
        usage: "stage cancel <stage_run_id>",
        summary: "Cancel a queued or running stage and print its new state.",
        output: "the stage detail after the transition",
        notes: &["Cancelling a terminal stage is refused with stage.conflict."],
    },
    CommandHelp {
        name: "stage delete",
        usage: "stage delete <stage_run_id>",
        summary: "Delete one diagnostic stage run and its artifact objects.",
        output: "the deleted stage_run_id",
        notes: &["A run and a research record are never touched."],
    },
    CommandHelp {
        name: "research create",
        usage: "research create --tier <model|strategy|portfolio> --hypothesis <text> --partition <name> --data-version <digest> --config <config_id> [--criteria <criteria_id>] --green-criteria <json> --code-commit <commit> [--baseline <id>] [--seed <n>] [--analytics <true|false>]",
        summary: "Create one v3 improvement-run pre-registration.",
        output: "improvement_id, tier, state, manifest fields, and timestamps",
        notes: &[
            "The server assigns the improvement_id and created_utc; the manifest is immutable.",
            "A repeated public create is a new pre-registration; an internal same-id create is idempotent.",
            "An improvement run is a coupled pipeline run: the config must carry a strategy, and model tier still runs strategy and portfolio.",
            "--criteria is required for a strategy or portfolio run; it is optional for model.",
        ],
    },
    CommandHelp {
        name: "research submit",
        usage: "research submit <improvement_id>",
        summary: "Submit the coupled pipeline run for a created pre-registration.",
        output: "the improvement detail with pipeline_run_id and state=submitted",
        notes: &[
            "A duplicate submit is refused with research.conflict.",
            "The canonical digest is linked when the run produces it, not at submission.",
        ],
    },
    CommandHelp {
        name: "research list",
        usage: "research list [--tier <tier>] [--state <state>] [--limit <n>]",
        summary: "List improvement runs in the active profile.",
        output: "one line per run: improvement_id, tier, state, decision, created_at, submitted_at, decided_at",
        notes: &["Rows are newest first."],
    },
    CommandHelp {
        name: "research show",
        usage: "research show <improvement_id>",
        summary: "Read one improvement run and lazily link a successful digest.",
        output: "state, decision, note, manifest, pipeline run, canonical digest, and timestamps",
        notes: &["A failed run remains submitted with no digest."],
    },
    CommandHelp {
        name: "research compare",
        usage: "research compare <improvement_id> [--baseline <id>]",
        summary: "Compare the candidate's published numbers with a baseline.",
        output: "candidate and baseline ids and digests, metric rows, and an unavailability note",
        notes: &[
            "The comparison reads model/report.json coverage or portfolio/metrics.json; it never recomputes a model or metric.",
            "A historical baseline row with no pipeline run has null baseline values.",
        ],
    },
    CommandHelp {
        name: "research decide",
        usage: "research decide <improvement_id> --decision <accepted|rejected|no-edge|invalidated|new-hypothesis> --note <text>",
        summary: "Record exactly one human decision and its registry row.",
        output: "the decided improvement detail",
        notes: &[
            "A non-empty note is required; an accepted decision also requires a succeeded run and canonical digest.",
            "A second decision is refused with research.conflict.",
            "An accepted decision appends one baseline; an invalidated decision appends one tombstone.",
        ],
    },
    CommandHelp {
        name: "baseline list",
        usage: "baseline list",
        summary: "List accepted baselines in the active profile.",
        output: "one line per baseline: baseline_id, tier, run_id, improvement_id, accepted_by, accepted_on, scope, supersedes",
        notes: &["Historical baseline rows are retained; no row is deleted."],
    },
    CommandHelp {
        name: "baseline show",
        usage: "baseline show <model|strategy|portfolio>",
        summary: "Show the current accepted baseline for one tier.",
        output: "the baseline row",
        notes: &["A tier with no accepted baseline returns research.not_found."],
    },
    CommandHelp {
        name: "invalidation list",
        usage: "invalidation list",
        summary: "List append-only invalidation tombstones.",
        output: "one line per tombstone: invalidation_id, date, commit, removed, reason, superseded_by",
        notes: &["The tombstone survives artifact cleanup."],
    },
    CommandHelp {
        name: "inspect candles",
        usage: "inspect candles <data_version>",
        summary: "Read a dataset's candle count and coverage.",
        output: "data_version, name, candles, first_bar, last_bar, bytes",
        notes: &["Inspection is read-only and re-reads the stored bytes."],
    },
    CommandHelp {
        name: "inspect timeframes",
        usage: "inspect timeframes <data_version>",
        summary: "Read a dataset's complete bars, gaps, and partial buckets per timeframe.",
        output: "one line per timeframe: code, bars, partial_buckets, gaps, missing, first_bar, last_bar",
        notes: &["The ladder is built by the data service and cached by content."],
    },
    CommandHelp {
        name: "inspect events",
        usage: "inspect events <data_version> --timeframe <tf>",
        summary: "Read a dataset's event batch for one timeframe.",
        output: "one JSON event record per line, in the gateway's availability order",
        notes: &["Event records carry numbers and codes; the shell does not relabel them."],
    },
    CommandHelp {
        name: "verify",
        usage: "verify <run_id>",
        summary: "Print the canonical digest the gateway recorded for a completed run.",
        output: "run_id and digest",
        notes: &[
            "The gateway computes the digest over the data artifacts; the shell never recomputes it.",
            "A run without a digest is refused rather than printed as zero.",
        ],
    },
    CommandHelp {
        name: "profile list",
        usage: "profile list",
        summary: "List the profiles the gateway knows, with their record counts.",
        output: "the active profile and one line per profile: id, name, datasets, runs, simulations",
        notes: &["The active profile is the local default unless --profile names another."],
    },
    CommandHelp {
        name: "profile create",
        usage: "profile create <name> [--id <profile_id>]",
        summary: "Create a profile, or return the existing one.",
        output: "profile_id, name, datasets, runs, simulations",
        notes: &[
            "Without --id the id is a slug of the name: lowercase, digits, and hyphens.",
            "The command does not change the local default; profile use does.",
        ],
    },
    CommandHelp {
        name: "profile use",
        usage: "profile use <profile_id>",
        summary: "Store the local default profile after the gateway confirms it exists.",
        output: "the active profile",
        notes: &[
            "An unknown profile is refused with profile.not_found and is not stored.",
            "An explicit --profile is never written to the local default.",
        ],
    },
    CommandHelp {
        name: "simulation list",
        usage: "simulation list [--status <status>] [--limit <n>]",
        summary: "List the research-plane simulation runs in the active profile.",
        output: "one line per simulation: sim_id, status, windows, marks, premise",
        notes: &["--status accepts draft, marking, reviewed, checked, or decided."],
    },
    CommandHelp {
        name: "simulation create",
        usage: "simulation create --premise <text> --bundle <digest> [--inputs <text>] --seed <n> --criteria <text>",
        summary: "Create a simulation run over a recorded model bundle.",
        output: "the server-assigned sim_id",
        notes: &[
            "The bundle is a simulation-<timeframe>.json digest from a model stage artifact.",
            "The default window is 400 bars; a shorter bundle selects no windows.",
            "The premise and criteria are recorded before the first mark.",
            "Both clients send the context inputs; the same text produces the same inputs digest.",
        ],
    },
    CommandHelp {
        name: "simulation windows",
        usage: "simulation windows <sim_id>",
        summary: "Select the simulation windows deterministically from its seed.",
        output: "the window selection the gateway returns",
        notes: &["The gateway owns the selection; the shell prints it unchanged."],
    },
    CommandHelp {
        name: "simulation mark",
        usage: "simulation mark <sim_id> --chart <chart> --bar <n> --action entry|exit --quality good|bad|neutral --side long|short [--note <text>]",
        summary: "Add one human mark to a simulation window.",
        output: "the server-assigned mark identity",
        notes: &[
            "The server assigns marked_time_utc and the mark id.",
            "A bar outside the window is refused with simulation.mark_invalid.",
        ],
    },
    CommandHelp {
        name: "simulation marks",
        usage: "simulation marks <sim_id> [--origin human|oracle]",
        summary: "List a simulation's human and oracle marks.",
        output: "one JSON mark record per line",
        notes: &["Omit --origin to read every mark."],
    },
    CommandHelp {
        name: "simulation oracle",
        usage: "simulation oracle <sim_id>",
        summary: "Ask the gateway for the deterministic oracle marks.",
        output: "one JSON mark record per line",
        notes: &["The oracle is synchronous and idempotent for the same inputs digest."],
    },
    CommandHelp {
        name: "simulation check",
        usage: "simulation check <sim_id>",
        summary: "Run the event study over the unmarked window.",
        output: "the check table and verdict",
        notes: &["Fewer than 30 events, or an unmarked window, is simulation.check_incomplete."],
    },
    CommandHelp {
        name: "simulation decide",
        usage: "simulation decide <sim_id> <test|refine|stop> [--note <text>]",
        summary: "Record the research decision and close marking.",
        output: "the decision record",
        notes: &["Marking after a decision is refused with simulation.locked."],
    },
    CommandHelp {
        name: "history list",
        usage: "history list --kind <run|stage|research|simulation|dataset> [--include-archived] [--limit <n>]",
        summary: "List one runtime-history kind in the active profile.",
        output: "one header and one deterministic line per record, including its archived state",
        notes: &[
            "Stage runs have no archive state.",
            "A dataset list is capped client-side when --limit is given.",
        ],
    },
    CommandHelp {
        name: "history archive",
        usage: "history archive --kind <run|research|simulation|dataset> --id <id> [--dry-run]",
        summary: "Archive one runtime record without deleting its bytes.",
        output: "archived <kind> <id>",
        notes: &[
            "A stage has no archive; use history erase.",
            "--dry-run prints the intent and calls nothing.",
        ],
    },
    CommandHelp {
        name: "history erase",
        usage: "history erase --kind <run|stage|research|simulation|dataset> --id <id> --confirm <id> [--dry-run]",
        summary: "Erase one archived runtime record after typed confirmation.",
        output: "erased <kind> <id> bytes=<n>",
        notes: &[
            "--confirm must equal --id.",
            "Succeeded runs, decided research records, checked or decided simulation runs, and referenced datasets refuse erase.",
            "A stage erase uses the existing stage delete path.",
        ],
    },
    CommandHelp {
        name: "help",
        usage: "help [<command>|all|glossary|workflows]",
        summary: "Print the command map, one command contract, or a reference topic.",
        output: "plain text",
        notes: &[
            "help all prints every contract; help glossary and help workflows print static topics.",
        ],
    },
    CommandHelp {
        name: "pack create",
        usage: "pack create <pack.json>",
        summary: "Register one local pack document.",
        output: "the pack record with its content id, lifecycle state, object key, and hash",
        notes: &[
            "The file body is the request; the server canonicalizes it and owns the content id.",
            "An identical document returns the existing pack with created behavior unchanged.",
        ],
    },
    CommandHelp {
        name: "pack list",
        usage: "pack list [--kind strategy|portfolio|execution] [--state draft|validated|frozen|retired]",
        summary: "List the packs in the active profile.",
        output: "one line per pack: pack_id, kind, state, name, version, owner, bytes, created_at",
        notes: &["Rows are sorted by pack_id."],
    },
    CommandHelp {
        name: "pack show",
        usage: "pack show <pack_id>",
        summary: "Read one pack record and its lifecycle history.",
        output: "pack identity, object key, hash, validation attempts, lifecycle events",
        notes: &["The server re-reads the stored object and verifies its hash before answering."],
    },
    CommandHelp {
        name: "pack validate",
        usage: "pack validate <pack_id>",
        summary: "Re-validate one draft pack.",
        output: "the updated pack record",
        notes: &[
            "Only a draft pack can be validated; a frozen pack is refused with pack.conflict.",
        ],
    },
    CommandHelp {
        name: "pack freeze",
        usage: "pack freeze <pack_id>",
        summary: "Freeze one validated pack.",
        output: "the updated pack record",
        notes: &[
            "Freeze is a human decision backed by a Quant Validator record.",
            "A frozen pack is immutable; a change is a new pack.",
        ],
    },
    CommandHelp {
        name: "pack retire",
        usage: "pack retire <pack_id>",
        summary: "Retire one frozen pack for new runs.",
        output: "the updated pack record",
        notes: &["A retired pack stays readable and is never deleted."],
    },
    CommandHelp {
        name: "pack fetch",
        usage: "pack fetch <pack_id> <file>",
        summary: "Download one pack's canonical bytes into a local file.",
        output: "the pack id, target file, byte count, and verified hash",
        notes: &["The bytes are verified against the content id before the file is written."],
    },
    CommandHelp {
        name: "signal create",
        usage: "signal create --model-artifact <id> --data-version <digest> --config <config_id> --strategy-pack <pack_id>",
        summary: "Compute one signal artifact from a frozen model artifact and strategy pack.",
        output: "the response schema, signal_id, artifact metadata, and created",
        notes: &[
            "The strategy service refuses a fold-mode pack before any model call or write.",
            "A deployment without the strategy service answers 503 service.unavailable.",
        ],
    },
    CommandHelp {
        name: "signal list",
        usage: "signal list [--limit <n>]",
        summary: "List signal artifact metadata in the active profile.",
        output: "one line per signal: signal_id, bytes, created_at",
        notes: &["The list carries metadata only; signal fetch reads the document."],
    },
    CommandHelp {
        name: "signal show",
        usage: "signal show <signal_id>",
        summary: "Read one signal artifact record.",
        output: "signal_id, kind, bytes, created_at, object_key, sha256",
        notes: &["The record carries no signal row, fill, or evaluation metric."],
    },
    CommandHelp {
        name: "signal fetch",
        usage: "signal fetch <signal_id> <file>",
        summary: "Download one signal document into a local file.",
        output: "the signal id, target file, byte count, and verified hash",
        notes: &["The bytes are verified against the content id before the file is written."],
    },
    CommandHelp {
        name: "run lineage",
        usage: "run lineage <run_id>",
        summary: "Read the research artifact references a run recorded.",
        output: "run_id, recorded_at, and one line per reference with kind, id, hash, and pack provenance",
        notes: &["A run with no recorded lineage is refused with run.lineage_not_found."],
    },
    CommandHelp {
        name: "simulation show",
        usage: "simulation show <sim_id>",
        summary: "Show one simulation run's recorded identity, criteria, and decision.",
        output: "sim_id, status, premise, bundle, inputs, inputs_digest, seed, criteria, data_version, model_version, registry_version, partition, created_at, counts, decision",
        notes: &["The same detail the browser shows; it is read-only."],
    },
    CommandHelp {
        name: "version",
        usage: "version",
        summary: "Read what the gateway is and which contracts it speaks.",
        output: "product, api, image_digest, and one line per contract",
        notes: &["The gateway reports the product, API, image, and every contract version."],
    },
    CommandHelp {
        name: "operations",
        usage: "operations",
        summary: "Read the evidence service's retention and startup cleanup snapshot.",
        output: "stage_retention_days, stage_store, and the last cleanup or none",
        notes: &["Only diagnostic stage artifacts expire; runs and evidence do not."],
    },
    CommandHelp {
        name: "simulation series",
        usage: "simulation series <sim_id> --chart <n>",
        summary: "Read one chart window's published series.",
        output: "the series object: candles, moving averages, panel, events, and levels",
        notes: &["The series is numeric and read-only; the chart renders what the server returns."],
    },
    CommandHelp {
        name: "simulation unmark",
        usage: "simulation unmark <sim_id> <mark_id>",
        summary: "Delete one human mark from a simulation run.",
        output: "the simulation id and the deleted mark id",
        notes: &["A decided run refuses unmark with simulation.locked."],
    },
    CommandHelp {
        name: "simulation check show",
        usage: "simulation check show <sim_id>",
        summary: "Read the stored event-study check for a simulation run.",
        output: "the stored check table and verdict",
        notes: &["A run with no stored check is refused with simulation.check_absent."],
    },
];

/// Whether `name` names a documented command.
pub(crate) fn is_command(name: &str) -> bool {
    COMMANDS.iter().any(|command| command.name == name)
}

/// Every registered command name, for the command-layer tests.
#[cfg(test)]
pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    COMMANDS.iter().map(|command| command.name)
}

/// The usage line a command is registered with, if the registry has it.
///
/// The parser reads this instead of carrying a second copy, so a usage error
/// and `help` cannot disagree about a command's arguments.
pub(crate) fn usage(name: &str) -> Option<&'static str> {
    COMMANDS
        .iter()
        .find(|command| command.name == name)
        .map(|command| command.usage)
}

/// Renders the selected help topic.
///
/// # Errors
///
/// Returns [`RunError::Usage`] for an unknown command, and [`RunError::Output`]
/// when the writer fails.
pub(crate) fn run_help(topic: &HelpTopic, writer: &mut impl Write) -> Result<(), RunError> {
    match topic {
        HelpTopic::Short => write_short(writer),
        HelpTopic::All => write_all(writer),
        HelpTopic::Glossary => render_glossary(writer),
        HelpTopic::Workflows => render_workflows(writer),
        HelpTopic::Command(name) => {
            let command = COMMANDS
                .iter()
                .find(|command| command.name == name)
                .ok_or_else(|| RunError::Usage(format!("unknown command '{name}'")))?;
            write_command(command, writer)
        }
    }
    .map_err(RunError::Output)?;
    writer.flush().map_err(RunError::Output)
}

fn write_short(writer: &mut impl Write) -> std::io::Result<()> {
    writeln!(writer, "QuantRule shell commands")?;
    writeln!(writer)?;
    for command in COMMANDS {
        writeln!(writer, "  {:<72} {}", command.usage, command.summary)?;
    }
    writeln!(writer)?;
    writeln!(writer, "Global flags, accepted by every command:")?;
    writeln!(
        writer,
        "  --profile <id>  Select the profile header (default: stored value, then default)."
    )?;
    writeln!(
        writer,
        "  --token <token>  Send Authorization: Bearer (default: QUANTRULE_TOKEN)."
    )?;
    writeln!(
        writer,
        "  --json          Print the gateway JSON instead of the human rendering."
    )?;
    writeln!(writer)?;
    writeln!(writer, "Environment:")?;
    writeln!(
        writer,
        "  QUANTRULE_API_URL  Gateway base (default: http://127.0.0.1:8080/api/v1)."
    )?;
    writeln!(
        writer,
        "  QUANTRULE_HOME     Local shell state (default: $HOME/.quantrule)."
    )?;
    writeln!(
        writer,
        "  QUANTRULE_TOKEN    Bearer token for a token-protected gateway; never printed."
    )?;
    writeln!(writer)?;
    writeln!(
        writer,
        "Type help <command> for the full contract, or help all for every contract."
    )?;
    writeln!(
        writer,
        "help glossary and help workflows print the reference topics."
    )
}

fn write_all(writer: &mut impl Write) -> std::io::Result<()> {
    for (index, command) in COMMANDS.iter().enumerate() {
        if index > 0 {
            writeln!(writer)?;
        }
        write_command(command, writer)?;
    }
    Ok(())
}

fn write_command(command: &CommandHelp, writer: &mut impl Write) -> std::io::Result<()> {
    writeln!(writer, "{}", command.name)?;
    writeln!(writer, "  usage:  {}", command.usage)?;
    writeln!(writer, "  does:   {}", command.summary)?;
    writeln!(writer, "  output: {}", command.output)?;
    for note in command.notes {
        writeln!(writer, "  note:   {note}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{COMMANDS, is_command};

    #[test]
    fn the_command_set_is_documented() {
        for name in [
            "health",
            "dataset list",
            "dataset show",
            "dataset upload",
            "config list",
            "config show",
            "run submit",
            "run status",
            "run list",
            "run fetch",
            "run cancel",
            "stage run model",
            "stage run strategy",
            "stage run portfolio",
            "stage explain",
            "stage list",
            "stage show",
            "stage events",
            "stage fetch",
            "stage cancel",
            "stage delete",
            "research create",
            "research submit",
            "research list",
            "research show",
            "research compare",
            "research decide",
            "baseline list",
            "baseline show",
            "invalidation list",
            "inspect candles",
            "inspect timeframes",
            "inspect events",
            "verify",
            "profile list",
            "profile create",
            "profile use",
            "simulation list",
            "simulation create",
            "simulation windows",
            "simulation mark",
            "simulation marks",
            "simulation oracle",
            "simulation check",
            "simulation decide",
            "history list",
            "history archive",
            "history erase",
            "help",
            "pack create",
            "pack list",
            "pack show",
            "pack validate",
            "pack freeze",
            "pack retire",
            "pack fetch",
            "signal create",
            "signal list",
            "signal show",
            "signal fetch",
            "run lineage",
            "version",
            "operations",
            "simulation series",
            "simulation unmark",
            "simulation check show",
        ] {
            assert!(is_command(name), "{name} must be documented");
        }
        assert_eq!(COMMANDS.len(), 67);
    }

    #[test]
    fn the_help_registry_matches_the_client_surface() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/client-parity/surface.json");
        let text = std::fs::read_to_string(&path).expect("the client surface fixture");
        let value: serde_json::Value = serde_json::from_str(&text).expect("surface JSON");
        let rows = value["commands"].as_array().expect("surface commands");
        let names: Vec<&str> = rows.iter().filter_map(|row| row["name"].as_str()).collect();
        let expected: Vec<&str> = COMMANDS.iter().map(|command| command.name).collect();
        assert_eq!(names, expected);
        for (row, command) in rows.iter().zip(COMMANDS) {
            assert_eq!(row["usage"].as_str(), Some(command.usage));
            assert_eq!(row["output"].as_str(), Some(command.output));
            let mut options: Vec<String> = Vec::new();
            let mut rest = command.usage;
            while let Some(index) = rest.find("--") {
                let after = &rest[index + 2..];
                let end = after
                    .find(|character: char| !(character.is_ascii_lowercase() || character == '-'))
                    .unwrap_or(after.len());
                let option = &after[..end];
                if option.is_empty() {
                    break;
                }
                if !options.iter().any(|value| value == option) {
                    options.push(option.to_owned());
                }
                rest = &after[end..];
            }
            let surface: Vec<&str> = row["options"]
                .as_array()
                .expect("surface options")
                .iter()
                .filter_map(|value| value.as_str())
                .collect();
            assert_eq!(surface, options);
        }
    }

    #[test]
    fn a_retired_stage_command_is_not_documented() {
        for name in [
            "candles",
            "candles-tolerant",
            "timeframes",
            "events",
            "report model",
            "run check",
            "strategy explain",
            "strategy run",
            "execution run",
            "portfolio replay",
            "backtest run",
            "qualify",
            "analytics evaluate",
            "fetch",
            "memory",
        ] {
            assert!(!is_command(name), "{name} must not be documented");
        }
    }
}
