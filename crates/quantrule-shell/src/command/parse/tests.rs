use super::{parse_argv, parse_line};
use crate::command::types::{Command, HelpTopic};

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn every_family_parses_its_leaf() {
    let cases = [
        (vec!["health"], "health"),
        (vec!["dataset", "list"], "list"),
        (vec!["dataset", "show", "sha256:a"], "show"),
        (vec!["dataset", "upload", "c.csv"], "upload"),
        (vec!["config", "list"], "list"),
        (vec!["config", "show", "cfg"], "show"),
        (vec!["run", "submit", "d", "c"], "submit"),
        (vec!["run", "status", "r"], "status"),
        (vec!["run", "list"], "list"),
        (vec!["run", "fetch", "r", "out"], "fetch"),
        (vec!["run", "cancel", "r"], "cancel"),
        (vec!["stage", "run", "model", "d", "c"], "model"),
        (vec!["stage", "run", "strategy", "m", "c"], "strategy"),
        (vec!["stage", "explain", "s", "--bar", "2"], "explain"),
        (vec!["stage", "list"], "list"),
        (vec!["stage", "show", "s"], "show"),
        (vec!["stage", "events", "s", "--timeframe", "5m"], "events"),
        (vec!["stage", "fetch", "s", "out"], "fetch"),
        (vec!["stage", "cancel", "s"], "cancel"),
        (vec!["stage", "delete", "s"], "delete"),
        (vec!["inspect", "candles", "d"], "candles"),
        (vec!["inspect", "timeframes", "d"], "timeframes"),
        (
            vec!["inspect", "events", "d", "--timeframe", "5m"],
            "events",
        ),
        (vec!["verify", "r"], "verify"),
        (vec!["profile", "list"], "list"),
        (vec!["profile", "create", "Research"], "create"),
        (vec!["profile", "use", "research"], "use"),
        (vec!["simulation", "list"], "list"),
        (vec!["simulation", "windows", "s"], "windows"),
        (
            vec![
                "simulation",
                "mark",
                "s",
                "--chart",
                "w1",
                "--bar",
                "4",
                "--action",
                "entry",
                "--quality",
                "good",
                "--side",
                "long",
            ],
            "mark",
        ),
        (vec!["simulation", "marks", "s"], "marks"),
        (vec!["simulation", "oracle", "s"], "oracle"),
        (vec!["simulation", "check", "s"], "check"),
        (vec!["simulation", "decide", "s", "test"], "decide"),
    ];
    for (tokens, _label) in cases {
        let parsed = parse_argv(&argv(&tokens)).expect("the command parses");
        assert!(parsed.is_some(), "{tokens:?}");
    }
}

#[test]
fn family_usage_errors_use_the_generated_contract() {
    for family in [
        "pack", "stage", "config", "dataset", "inspect", "profile", "history", "signal",
    ] {
        let error = parse_line(family).expect_err(family);
        let text = error.to_string();
        let expected = crate::command::help::family_usage(family);
        assert!(
            text.contains(&expected),
            "{family} usage error drifted from the generated contract: {text}"
        );
    }
}

#[test]
fn a_global_profile_is_removed_from_the_command() {
    let parsed = parse_line("--profile research run list")
        .expect("the line parses")
        .expect("a command");
    assert_eq!(parsed.globals.profile.as_deref(), Some("research"));
    assert!(matches!(parsed.command, Command::RunList { .. }));
}

#[test]
fn a_global_json_flag_is_removed_from_the_command() {
    let parsed = parse_line("health --json")
        .expect("the line parses")
        .expect("a command");
    assert!(parsed.globals.json);
    assert!(matches!(parsed.command, Command::Health));
}

#[test]
fn help_topics_accept_every_command_word() {
    assert_eq!(
        parse_line("help all").expect("parses").expect("command"),
        crate::command::types::Invocation {
            globals: Default::default(),
            name: "help",
            command: Command::Help(HelpTopic::All),
        }
    );
    assert!(matches!(
        parse_line("help run status")
            .expect("parses")
            .expect("command")
            .command,
        Command::Help(HelpTopic::Command(_))
    ));
    assert!(matches!(
        parse_line("help stage run model")
            .expect("parses")
            .expect("command")
            .command,
        Command::Help(HelpTopic::Command(name)) if name == "stage run model"
    ));
}

#[test]
fn every_contract_command_is_displayable_through_help() {
    for command in crate::command::generated::COMMANDS {
        let line = format!("help {}", command.name);
        let parsed = parse_line(&line)
            .unwrap_or_else(|error| panic!("{line} did not parse: {error:?}"))
            .unwrap_or_else(|| panic!("{line} did not produce a command"));
        assert!(
            matches!(
                parsed.command,
                Command::Help(HelpTopic::Command(ref name)) if name == command.name
            ),
            "{line} did not select {}",
            command.name
        );
    }
}

#[test]
fn a_simulation_create_carries_every_required_option() {
    let bundle = format!("sha256:{}", "a".repeat(64));
    let parsed = parse_line(&format!(
        "simulation create --premise p --bundle {bundle} --inputs context --seed 7 --criteria c"
    ))
    .expect("the line parses")
    .expect("a command");
    assert!(matches!(
        parsed.command,
        Command::SimulationCreate {
            seed: 7,
            ref inputs,
            ..
        } if inputs == "context"
    ));
}

#[test]
fn an_unknown_option_is_rejected() {
    assert!(parse_line("run list --path /tmp").is_err());
}

#[test]
fn a_duplicate_profile_is_rejected() {
    assert!(parse_line("--profile a --profile b health").is_err());
}

#[test]
fn a_global_token_is_removed_from_the_command() {
    let parsed = parse_line("--token secret-token health")
        .expect("the line parses")
        .expect("a command");
    assert_eq!(
        parsed
            .globals
            .token
            .as_ref()
            .map(super::BearerToken::as_str),
        Some("secret-token")
    );
    assert!(matches!(parsed.command, Command::Health));
}

#[test]
fn a_token_after_the_command_is_still_global() {
    let parsed = parse_line("dataset list --token=secret-token")
        .expect("the line parses")
        .expect("a command");
    assert_eq!(
        parsed
            .globals
            .token
            .as_ref()
            .map(super::BearerToken::as_str),
        Some("secret-token")
    );
    assert!(matches!(parsed.command, Command::DatasetList));
}

#[test]
fn a_duplicate_token_is_rejected() {
    assert!(parse_line("--token a --token b health").is_err());
}

#[test]
fn an_empty_or_spaced_token_is_rejected_without_echoing_it() {
    for line in ["--token= health", "--token 'two words' health"] {
        let error = parse_line(line).expect_err("the token is invalid");
        let rendered = error.to_string();
        assert!(!rendered.contains("two words"), "{rendered}");
        assert!(rendered.contains("--token"), "{rendered}");
    }
}

#[test]
fn history_list_parses_a_kind_and_the_history_filters() {
    let parsed = parse_line("history list --kind run --include-archived --limit 5")
        .expect("the line parses")
        .expect("a command");
    match parsed.command {
        Command::HistoryList {
            kind,
            include_archived,
            limit,
        } => {
            assert_eq!(kind.as_str(), "run");
            assert!(include_archived);
            assert_eq!(limit, Some(5));
        }
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn history_archive_refuses_a_stage() {
    let error =
        parse_line("history archive --kind stage --id x").expect_err("a stage has no archive");
    assert!(error.to_string().contains("no archive"), "{error}");
}

#[test]
fn history_erase_requires_the_exact_confirmation() {
    assert!(parse_line("history erase --kind run --id a --confirm b").is_err());
    let parsed = parse_line("history erase --kind run --id a --confirm a --dry-run")
        .expect("the line parses")
        .expect("a command");
    assert!(matches!(
        parsed.command,
        Command::HistoryErase { dry_run: true, .. }
    ));
}

#[test]
fn history_rejects_an_unknown_kind() {
    assert!(parse_line("history list --kind config").is_err());
}

const PACK_ID: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const SIGNAL_ID: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
const MODEL_ID: &str = "sha256:3333333333333333333333333333333333333333333333333333333333333333";
const DATA_ID: &str = "sha256:4444444444444444444444444444444444444444444444444444444444444444";

#[test]
fn pack_family_parses_every_leaf() {
    for line in [
        "pack create ./packs/strategy.json",
        "pack list --kind strategy --state frozen",
        &format!("pack show {PACK_ID}"),
        &format!("pack validate {PACK_ID}"),
        &format!("pack freeze {PACK_ID}"),
        &format!("pack retire {PACK_ID}"),
        &format!("pack fetch {PACK_ID} ./packs/out.json"),
    ] {
        assert!(
            parse_line(line).expect("the line parses").is_some(),
            "{line}"
        );
    }
}

#[test]
fn signal_family_parses_every_leaf() {
    let create = format!(
        "signal create --model-artifact {MODEL_ID} --data-version {DATA_ID} --config cfg_abc --strategy-pack {PACK_ID}"
    );
    for line in [
        create.as_str(),
        "signal list --limit 5",
        &format!("signal show {SIGNAL_ID}"),
        &format!("signal fetch {SIGNAL_ID} ./signals/out.json"),
    ] {
        assert!(
            parse_line(line).expect("the line parses").is_some(),
            "{line}"
        );
    }
    assert!(matches!(
        parse_line(&create).expect("parses").expect("command").command,
        Command::SignalCreate { ref config_id, .. } if config_id == "cfg_abc"
    ));
}

#[test]
fn a_bad_pack_kind_state_or_digest_is_a_usage_error() {
    for line in [
        "pack list --kind book",
        "pack list --state deleted",
        &format!("pack show sha256:{}", "z".repeat(64)),
        &format!("pack fetch {PACK_ID} ./out.json --extra"),
    ] {
        assert!(parse_line(line).is_err(), "{line}");
    }
}

#[test]
fn signal_create_requires_every_reference() {
    assert!(parse_line("signal create --config cfg_abc").is_err());
    assert!(
        parse_line(&format!(
            "signal create --model-artifact {MODEL_ID} --data-version {DATA_ID} --config cfg_abc"
        ))
        .is_err(),
        "the strategy pack is required"
    );
    assert!(
        parse_line(&format!(
            "signal create --model-artifact not-a-digest --data-version {DATA_ID} --config cfg_abc --strategy-pack {PACK_ID}"
        ))
        .is_err()
    );
}

#[test]
fn run_lineage_parses_one_run_id() {
    assert!(matches!(
        parse_line("run lineage run-1").expect("parses").expect("command").command,
        Command::RunLineage { ref run_id } if run_id == "run-1"
    ));
    assert!(parse_line("run lineage").is_err());
}

#[test]
fn a_literal_global_flag_is_an_option_value_not_a_global() {
    let parsed = parse_line("run annotate r --note --json")
        .expect("the line parses")
        .expect("a command");
    assert!(!parsed.globals.json);
    assert!(matches!(
        parsed.command,
        Command::RunAnnotate { note: Some(ref note), .. } if note == "--json"
    ));

    let token = parse_line("run annotate r --note --token=secret-token")
        .expect("the line parses")
        .expect("a command");
    assert!(token.globals.token.is_none());
    assert!(matches!(
        token.command,
        Command::RunAnnotate { note: Some(ref note), .. } if note == "--token=secret-token"
    ));
}

#[test]
fn a_literal_profile_value_is_not_stolen_by_the_global_parser() {
    let parsed = parse_line("run annotate r --note --profile")
        .expect("the line parses")
        .expect("a command");
    assert!(parsed.globals.profile.is_none());
    assert!(matches!(
        parsed.command,
        Command::RunAnnotate { note: Some(ref note), .. } if note == "--profile"
    ));

    // The trailing argument is unexpected, not a stolen `--profile alpha`.
    let error = parse_line("run annotate r --note --profile alpha")
        .expect_err("the extra argument is refused");
    assert!(
        error.to_string().contains("unexpected argument 'alpha'"),
        "{error}"
    );
}

#[test]
fn a_double_dash_terminates_global_and_option_parsing() {
    let parsed = parse_line("profile create -- --json")
        .expect("the line parses")
        .expect("a command");
    assert!(!parsed.globals.json);
    assert!(matches!(
        parsed.command,
        Command::ProfileCreate { ref name, .. } if name == "--json"
    ));
}

/// The checked-in client contract, the source the parser tables are generated from.
const CONTRACT: &str = include_str!("../../../../../contracts/client-surface.json");

fn digest() -> String {
    format!("sha256:{}", "a".repeat(64))
}

/// A valid value for a contract positional, chosen by its name.
fn sample_positional(name: &str) -> String {
    match name {
        "data_version"
        | "model_artifact_id"
        | "decisions_artifact_id"
        | "pack_id"
        | "signal_id" => digest(),
        "config_id" => "cfg".to_owned(),
        "run_id" => "run-1".to_owned(),
        "directory" => "out".to_owned(),
        "file" => "out.json".to_owned(),
        "csv-path" => "candles.csv".to_owned(),
        "pack.json" => "pack.json".to_owned(),
        "tier" => "model".to_owned(),
        "decision" => "test".to_owned(),
        "profile_id" => "research".to_owned(),
        "name" => "Research".to_owned(),
        _ => "sample".to_owned(),
    }
}

/// A valid value for a contract option, chosen by its type and enum values.
fn sample_option(name: &str, values: &[serde_json::Value], kind: &str) -> String {
    if let Some(first) = values.first().and_then(serde_json::Value::as_str) {
        return first.to_owned();
    }
    if matches!(kind, "integer" | "number") {
        return "1".to_owned();
    }
    match name {
        "model-artifact" | "data-version" | "bundle" | "strategy-pack" => digest(),
        "green-criteria" => "{}".to_owned(),
        "id" | "confirm" => "research".to_owned(),
        _ => "sample".to_owned(),
    }
}

/// One complete contract line, optionally omitting one option.
fn contract_line(command: &serde_json::Value, skip: Option<&str>) -> String {
    let name = command["name"].as_str().expect("a command name");
    let mut tokens: Vec<String> = name.split(' ').map(str::to_owned).collect();
    for positional in command["positionals"]
        .as_array()
        .expect("command positionals")
    {
        let positional = positional["name"].as_str().expect("a positional name");
        tokens.push(sample_positional(positional));
    }
    for option in command["options"].as_array().expect("command options") {
        let option_name = option["name"].as_str().expect("an option name");
        if skip == Some(option_name) {
            continue;
        }
        tokens.push(format!("--{option_name}"));
        if option["kind"].as_str() == Some("value") {
            let values = option["values"].as_array().expect("option values");
            let kind = option["type"].as_str().expect("an option type");
            tokens.push(sample_option(option_name, values, kind));
        }
    }
    tokens.join(" ")
}

#[test]
fn every_contract_option_is_accepted_by_the_parser() {
    use crate::command::generated;

    let contract: serde_json::Value =
        serde_json::from_str(CONTRACT).expect("the client contract is JSON");
    let commands = contract["commands"].as_array().expect("contract commands");
    let mut covered = 0;
    for command in commands {
        let options = command["options"].as_array().expect("command options");
        if options.is_empty() {
            continue;
        }
        let name = command["name"].as_str().expect("a command name");
        let line = contract_line(command, None);
        parse_line(&line)
            .unwrap_or_else(|error| panic!("{name} rejects its contract options: {error}\n{line}"));
        covered += 1;

        let mut table: Vec<&str> = generated::option_names(name).to_vec();
        table.extend_from_slice(generated::flag_names(name));
        for option in options {
            let option_name = option["name"].as_str().expect("an option name");
            assert!(
                table.contains(&option_name),
                "{name} --{option_name} is missing from the generated parser table"
            );
            if option["required"].as_bool() == Some(true) {
                let line = contract_line(command, Some(option_name));
                assert!(
                    parse_line(&line).is_err(),
                    "{name} accepts a line without required --{option_name}: {line}"
                );
            }
        }
    }
    assert_eq!(covered, 41, "the contract commands with options changed");
}

fn placeholder(value_type: &str, values: &[serde_json::Value], min: Option<i64>) -> String {
    if let Some(value) = values.first().and_then(serde_json::Value::as_str) {
        return value.to_owned();
    }
    match value_type {
        "digest" => digest(),
        "integer" | "number" => min.map_or_else(|| String::from("1"), |value| value.to_string()),
        "boolean" => String::from("true"),
        "json" => String::from("{}"),
        "directory" => String::from("/tmp"),
        _ => String::from("x"),
    }
}

#[test]
fn every_contract_command_parses_with_its_required_inputs() {
    let contract: serde_json::Value =
        serde_json::from_str(CONTRACT).expect("the client contract is JSON");
    let commands = contract["commands"].as_array().expect("contract commands");
    for command in commands {
        let name = command["name"].as_str().expect("a command name");
        let mut argv: Vec<String> = name.split_whitespace().map(str::to_owned).collect();
        for positional in command["positionals"]
            .as_array()
            .expect("command positionals")
        {
            if positional["required"].as_bool() != Some(true) {
                continue;
            }
            let positional_name = positional["name"].as_str().expect("a positional name");
            let value_type = positional["type"].as_str().expect("a positional type");
            let values = positional["values"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            argv.push(match positional_name {
                "tier" => String::from("model"),
                "partition" => String::from("model_dev"),
                _ => placeholder(value_type, values, None),
            });
        }
        for option in command["options"].as_array().expect("command options") {
            let option_name = option["name"].as_str().expect("an option name");
            argv.push(format!("--{option_name}"));
            if option["kind"].as_str() == Some("value") {
                let value_type = option["type"].as_str().expect("an option type");
                let values = option["values"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let min = option["min"].as_i64();
                argv.push(placeholder(value_type, values, min));
            }
        }
        let parsed =
            parse_argv(&argv).unwrap_or_else(|error| panic!("{argv:?} did not parse: {error:?}"));
        assert!(parsed.is_some(), "{argv:?} produced no command for {name}");
    }
}

#[test]
fn the_contract_declares_every_improvement_partition() {
    use quantrule_api::ImprovementPartition;

    let expected: Vec<&str> = [
        ImprovementPartition::ModelDev,
        ImprovementPartition::ModelValidation,
        ImprovementPartition::ModelConfirmation,
        ImprovementPartition::StrategyDev,
        ImprovementPartition::StrategyValidation,
        ImprovementPartition::PortfolioDev,
        ImprovementPartition::PortfolioHoldout,
    ]
    .into_iter()
    .map(ImprovementPartition::as_str)
    .collect();
    let contract: serde_json::Value =
        serde_json::from_str(CONTRACT).expect("the client contract is JSON");
    let commands = contract["commands"].as_array().expect("contract commands");
    for id in ["research.create", "research.validate"] {
        let command = commands
            .iter()
            .find(|command| command["id"] == id)
            .unwrap_or_else(|| panic!("{id} is missing"));
        let values = command["options"]
            .as_array()
            .expect("command options")
            .iter()
            .find(|option| option["name"] == "partition")
            .unwrap_or_else(|| panic!("{id} has no partition option"))["values"]
            .as_array()
            .expect("partition values")
            .iter()
            .map(|value| value.as_str().expect("a partition string"))
            .collect::<Vec<_>>();
        assert_eq!(values, expected, "{id} partition options");
    }
    for view in [
        "ImprovementManifest",
        "PartitionCoverage",
        "ResearchValidation",
    ] {
        let values = contract["views"][view]["fields"]
            .as_array()
            .expect("view fields")
            .iter()
            .find(|field| field["name"] == "partition")
            .unwrap_or_else(|| panic!("{view} has no partition field"))["values"]
            .as_array()
            .expect("partition values")
            .iter()
            .map(|value| value.as_str().expect("a partition string"))
            .collect::<Vec<_>>();
        assert_eq!(values, expected, "{view}.partition");
    }
    let line = format!(
        "research create --tier model --hypothesis h --partition model_confirmation --data-version {} --config cfg --green-criteria {{}} --code-commit c",
        digest()
    );
    assert!(
        parse_line(&line).expect("parse").is_some(),
        "the parser accepts model_confirmation"
    );
}
