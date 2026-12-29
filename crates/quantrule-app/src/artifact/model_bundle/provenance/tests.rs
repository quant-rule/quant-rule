//! Regression tests for the model bundle's strategy-only reuse invariant.
//!
//! The model artifact is upstream of strategy. A change to the strategy file or
//! its name must change the run config identity but not the model bundle files
//! or the content address computed over them.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::Digest;
use serde_json::Value;

use super::{config_files, panel_provenance, resolve_spec_path};
use crate::artifact::model_bundle::model_bundle_from;
use crate::config::RunConfig;
use crate::config::spec::v2::parse_model_spec_v2;
use crate::pipeline;

static NEXT: AtomicU64 = AtomicU64::new(1);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "quantrule-model-reuse-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("the fixture directory is created");
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../quantrule-data-service/tests/fixtures/config/valid-v4");
        for name in [
            "run.json",
            "data.json",
            "model.json",
            "execution.json",
            "portfolio.json",
            "strategy.json",
        ] {
            fs::copy(source.join(name), root.join(name)).expect("the fixture file is copied");
        }

        // The model reads only the candles; the catalogued source path is not
        // available in a unit test.
        let data_path = root.join("data.json");
        let mut data: Value = serde_json::from_str(
            &fs::read_to_string(&data_path).expect("the data fixture is readable"),
        )
        .expect("the data fixture is JSON");
        data["source"]["path"] = serde_json::json!("candles.csv");
        fs::write(
            data_path,
            serde_json::to_vec_pretty(&data).expect("the data fixture is JSON"),
        )
        .expect("the data fixture is written");

        let mut csv = String::from("Date,Open,High,Low,Close,Volume\n");
        for offset in 0..300_u32 {
            let hour = offset / 60;
            let minute = offset % 60;
            let open = 100.0 + f64::from(offset) * 0.01;
            csv.push_str(&format!(
                "2024-01-01 {hour:02}:{minute:02}:00+00:00,{open},{},{},{},10\n",
                open + 0.5,
                open - 0.5,
                open + 0.25
            ));
        }
        fs::write(root.join("candles.csv"), csv).expect("the candle fixture is written");
        Self { root }
    }

    fn load(&self) -> RunConfig {
        RunConfig::load(&self.root.join("run.json")).expect("the fixture run is valid")
    }

    fn set_model_timeframes(&self, timeframes: &[&str]) {
        let run_path = self.root.join("run.json");
        let mut run: Value = serde_json::from_str(
            &fs::read_to_string(&run_path).expect("the run fixture is readable"),
        )
        .expect("the run fixture is JSON");
        run["model_timeframes"] = serde_json::json!(timeframes);
        fs::write(
            &run_path,
            serde_json::to_vec_pretty(&run).expect("the run fixture is JSON"),
        )
        .expect("the run fixture is written");
    }

    fn rename_strategy(&self, name: &str) {
        fs::rename(self.root.join("strategy.json"), self.root.join(name))
            .expect("the strategy file is renamed");
        let run_path = self.root.join("run.json");
        let mut run: Value = serde_json::from_str(
            &fs::read_to_string(&run_path).expect("the run fixture is readable"),
        )
        .expect("the run fixture is JSON");
        run["strategy"] = serde_json::json!(name);
        fs::write(
            &run_path,
            serde_json::to_vec_pretty(&run).expect("the run fixture is JSON"),
        )
        .expect("the run fixture is written");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn artifact_digests(root: &Path) -> BTreeMap<String, Digest> {
    let mut digests = BTreeMap::new();
    for entry in fs::read_dir(root).expect("the bundle is readable") {
        let entry = entry.expect("the bundle entry is readable");
        let path = entry.path();
        if path.is_file() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = fs::read(&path).expect("the artifact is readable");
            digests.insert(name, Digest::sha256(&bytes));
        }
    }
    digests
}

fn set_digest(entries: &BTreeMap<String, Digest>) -> Digest {
    let entries: Vec<(String, Digest)> = entries
        .iter()
        .map(|(name, digest)| (name.clone(), digest.clone()))
        .collect();
    Digest::canonical(&entries)
}

#[test]
fn a_v4_model_bundle_lists_no_strategy_file() {
    let fixture = Fixture::new("files");
    let config = fixture.load();
    assert_eq!(
        config_files(&config),
        vec![
            "run.json".to_owned(),
            "data.json".to_owned(),
            "model.json".to_owned(),
            "execution.json".to_owned(),
            "portfolio.json".to_owned(),
        ]
    );
}

#[test]
fn a_subset_model_ladder_bundle_describes_only_the_computed_frames() {
    let fixture = Fixture::new("subset");
    fixture.set_model_timeframes(&["1m", "1h"]);
    let config = fixture.load();
    assert_eq!(
        config.model_ladder,
        Some(vec![
            quantrule_data::Timeframe::M1,
            quantrule_data::Timeframe::H1
        ])
    );
    let model = pipeline::run_model(&config).expect("the subset model runs");
    let bundle = model_bundle_from(&config, &fixture.root.join("out-subset"), &model)
        .expect("the subset bundle is written");

    let report: Value = serde_json::from_slice(
        &fs::read(bundle.path.join("report.json")).expect("the report is readable"),
    )
    .expect("the report is JSON");
    let frames = report["flat_report"]["timeframes"]
        .as_array()
        .expect("the report frames");
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0]["timeframe_secs"], 60);
    assert_eq!(frames[1]["timeframe_secs"], 3_600);
    for frame in frames {
        assert!(
            frame["bars"].as_u64().expect("a bar count") > 0,
            "a computed frame has no bars: {frame}"
        );
    }

    let result: Value = serde_json::from_slice(
        &fs::read(bundle.path.join("result.json")).expect("the result is readable"),
    )
    .expect("the result is JSON");
    assert_eq!(result["ladder"], serde_json::json!([60, 3_600]));
    let result_frames = result["timeframes"].as_array().expect("the result frames");
    assert_eq!(result_frames.len(), 2);

    let provenance: Value = serde_json::from_slice(
        &fs::read(bundle.path.join("provenance.json")).expect("the provenance is readable"),
    )
    .expect("the provenance is JSON");
    assert_eq!(
        provenance["config"]["ladder"],
        serde_json::json!(["1m", "1h"])
    );

    let summary = fs::read_to_string(bundle.path.join("summary.txt")).expect("the summary");
    assert!(summary.contains("ladder: 1m 1h"), "{summary}");

    let readings = fs::read_to_string(bundle.path.join("readings.csv")).expect("the readings");
    let mut csv_frames: Vec<u64> = readings
        .lines()
        .skip(1)
        .filter_map(|line| line.split(',').next())
        .filter_map(|value| value.parse().ok())
        .collect();
    csv_frames.sort_unstable();
    csv_frames.dedup();
    assert_eq!(csv_frames, vec![60, 3_600]);

    for name in ["events.csv", "levels.csv", "legs.csv"] {
        let rows = fs::read_to_string(bundle.path.join(name)).expect("the csv");
        assert!(
            rows.lines().skip(1).all(|line| {
                line.split(',')
                    .next()
                    .and_then(|value| value.parse::<u64>().ok())
                    .is_some_and(|frame| frame == 60 || frame == 3_600)
            }),
            "{name} names a frame outside the model ladder"
        );
    }
}

#[test]
fn a_strategy_only_rename_keeps_the_model_bundle_identity() {
    let fixture = Fixture::new("rename");
    let original = fixture.load();
    let original_files = config_files(&original);
    let original_model = pipeline::run_model(&original).expect("the original model runs");
    let original_bundle = model_bundle_from(
        &original,
        &fixture.root.join("out-original"),
        &original_model,
    )
    .expect("the original bundle is written");

    fixture.rename_strategy("strategy-renamed.json");
    let renamed = fixture.load();
    assert_eq!(renamed.model_input_hash, original.model_input_hash);
    assert_ne!(renamed.config_hash, original.config_hash);
    assert_eq!(config_files(&renamed), original_files);

    let renamed_model = pipeline::run_model(&renamed).expect("the renamed model runs");
    let renamed_bundle =
        model_bundle_from(&renamed, &fixture.root.join("out-renamed"), &renamed_model)
            .expect("the renamed bundle is written");

    let first = artifact_digests(&original_bundle.path);
    let second = artifact_digests(&renamed_bundle.path);
    assert_eq!(first, second);
    assert_eq!(first.get("provenance.json"), second.get("provenance.json"));
    assert_eq!(set_digest(&first), set_digest(&second));
}

#[test]
fn a_v4_strategy_content_change_keeps_the_model_bundle_identity() {
    let fixture = Fixture::new("content");
    let original = fixture.load();
    let original_model = pipeline::run_model(&original).expect("the original model runs");
    let original_bundle = model_bundle_from(
        &original,
        &fixture.root.join("out-original"),
        &original_model,
    )
    .expect("the original bundle is written");

    let strategy_path = fixture.root.join("strategy.json");
    let mut strategy: Value = serde_json::from_str(
        &fs::read_to_string(&strategy_path).expect("the strategy is readable"),
    )
    .expect("the strategy is JSON");
    strategy["risk"]["reward_to_risk"] = serde_json::json!(1.25);
    fs::write(
        &strategy_path,
        serde_json::to_vec_pretty(&strategy).expect("the changed strategy is JSON"),
    )
    .expect("the changed strategy is written");
    let changed = fixture.load();
    assert_eq!(changed.model_input_hash, original.model_input_hash);
    assert_ne!(changed.config_hash, original.config_hash);

    let changed_model = pipeline::run_model(&changed).expect("the changed model runs");
    let changed_bundle =
        model_bundle_from(&changed, &fixture.root.join("out-changed"), &changed_model)
            .expect("the changed bundle is written");

    let first = artifact_digests(&original_bundle.path);
    let second = artifact_digests(&changed_bundle.path);
    assert_eq!(first, second);
    assert_eq!(first.get("provenance.json"), second.get("provenance.json"));
    assert_eq!(set_digest(&first), set_digest(&second));
}

const PANEL_SPEC: &str = r#"
{
  "schema": "quantrule.model-spec/v2",
  "id": "M2.1",
  "family": "M2",
  "instrument": "XAU",
  "timeframes": [3600],
  "readings": {
    "ema": {"fast": 10, "mid": 30, "slow": 90},
    "rsi": {"period": 10}
  },
  "active_events": ["signal.rsi_threshold"],
  "prediction": {
    "kind": "vote",
    "long": ["signal.rsi_threshold"],
    "short": [],
    "min_votes": 1
  },
  "panel": {
    "leader": "BTC",
    "sources": {"BTC": "btc.csv"}
  },
  "session": {
    "zone": "london",
    "start_hour": 8,
    "end_hour": 16,
    "opening_range_bars": 2
  }
}
"#;

#[test]
fn panel_provenance_fails_closed_on_missing_or_non_file_sources() {
    let fixture = Fixture::new("panel-provenance");
    let config = fixture.load();
    let parsed = parse_model_spec_v2(PANEL_SPEC).expect("the panel spec parses");
    let spec_path = fixture.root.join("panel-spec.json");

    let missing = panel_provenance(&spec_path, &parsed, &config)
        .expect_err("a missing panel source must fail");
    assert!(missing.contains("btc.csv"), "{missing}");

    let directory = fixture.root.join("btc.csv");
    fs::create_dir_all(&directory).expect("the directory fixture exists");
    let directory_error = panel_provenance(&spec_path, &parsed, &config)
        .expect_err("a directory panel source must fail");
    assert!(
        directory_error.contains("not a regular file"),
        "{directory_error}"
    );
    fs::remove_dir_all(&directory).expect("the directory fixture is removed");

    fs::write(&directory, b"not-a-csv").expect("the panel fixture file exists");
    let provenance =
        panel_provenance(&spec_path, &parsed, &config).expect("a readable panel source hashes");
    let btc = provenance
        .iter()
        .find(|entry| entry["instrument"] == "BTC")
        .expect("the BTC panel source is recorded");
    assert!(
        btc["content_hash"]
            .as_str()
            .is_some_and(|hash| hash.starts_with("sha256:") && hash.len() > "sha256:".len()),
        "{btc}"
    );
}

#[test]
fn panel_source_paths_must_stay_inside_the_spec_directory() {
    let base =
        std::env::temp_dir().join(format!("quantrule-panel-path-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let spec_dir = base.join("spec");
    fs::create_dir_all(spec_dir.join("sub")).expect("spec directory");
    fs::write(spec_dir.join("btc.csv"), "fixture").expect("relative fixture");
    let spec = spec_dir.join("model.json");
    let resolved = resolve_spec_path(&spec, "btc.csv").expect("relative path");
    assert_eq!(
        resolved,
        fs::canonicalize(spec_dir.join("btc.csv")).expect("canonical")
    );
    assert!(resolve_spec_path(&spec, "sub/btc.csv").is_ok());
    for source in [
        "",
        "   ",
        "/etc/passwd",
        "../btc.csv",
        "sub/../btc.csv",
        "./btc.csv",
    ] {
        assert!(
            resolve_spec_path(&spec, source).is_err(),
            "unsafe source accepted: {source}"
        );
    }
    #[cfg(unix)]
    {
        let outside = base.join("outside.csv");
        fs::write(&outside, "outside").expect("outside fixture");
        let link = spec_dir.join("escape.csv");
        std::os::unix::fs::symlink(&outside, &link).expect("file symlink");
        assert!(
            resolve_spec_path(&spec, "escape.csv").is_err(),
            "symlink to a file outside the spec directory must be rejected"
        );
        let outside_dir = base.join("outside-dir");
        fs::create_dir_all(&outside_dir).expect("outside directory");
        fs::write(outside_dir.join("data.csv"), "outside").expect("outside data");
        let dir_link = spec_dir.join("linkdir");
        std::os::unix::fs::symlink(&outside_dir, &dir_link).expect("directory symlink");
        assert!(
            resolve_spec_path(&spec, "linkdir/data.csv").is_err(),
            "symlink to a directory outside the spec directory must be rejected"
        );
    }
    let _ = fs::remove_dir_all(&base);
}
