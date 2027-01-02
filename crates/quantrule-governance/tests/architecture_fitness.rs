//! Architecture fitness checks over the workspace manifests.
//!
//! These are deterministic, text-level checks of the crate dependency graph:
//! no cycle and no forbidden gateway/runtime engine dependency. They complement
//! the gateway's deeper source/service boundary test without adding tooling.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn package_name(manifest: &str, fallback: &str) -> String {
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("name = ").map(str::trim))
        .map(|value| value.trim_matches('"').to_owned())
        .unwrap_or_else(|| fallback.to_owned())
}

fn workspace_dependencies(manifest: &str) -> BTreeSet<String> {
    let mut in_dependencies = false;
    let mut deps = BTreeSet::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_dependencies = line
                .trim_start_matches('[')
                .trim_end_matches(']')
                .ends_with("dependencies");
            continue;
        }
        if !in_dependencies || line.starts_with('#') {
            continue;
        }
        let name = line
            .split_once('=')
            .map(|(key, _)| key.trim())
            .unwrap_or("");
        if name.starts_with("quantrule-") {
            deps.insert(name.to_owned());
        }
    }
    deps
}

fn workspace_graph(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let mut graph = BTreeMap::new();
    let crates_dir = root.join("crates");
    let entries = fs::read_dir(&crates_dir).expect("crates directory");
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest_path = path.join("Cargo.toml");
        let Ok(manifest) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let name = package_name(&manifest, &entry.file_name().to_string_lossy());
        let deps = workspace_dependencies(&manifest);
        graph.insert(name, deps);
    }
    graph
}

fn has_cycle(graph: &BTreeMap<String, BTreeSet<String>>) -> bool {
    fn visit(
        node: &str,
        graph: &BTreeMap<String, BTreeSet<String>>,
        visiting: &mut BTreeSet<String>,
        done: &mut BTreeSet<String>,
    ) -> bool {
        if done.contains(node) {
            return false;
        }
        if !visiting.insert(node.to_owned()) {
            return true;
        }
        if let Some(edges) = graph.get(node) {
            for target in edges {
                if graph.contains_key(target) && visit(target, graph, visiting, done) {
                    return true;
                }
            }
        }
        visiting.remove(node);
        done.insert(node.to_owned());
        false
    }
    let mut visiting = BTreeSet::new();
    let mut done = BTreeSet::new();
    graph
        .keys()
        .any(|node| visit(node, graph, &mut visiting, &mut done))
}

#[test]
fn workspace_crate_dependencies_are_acyclic() {
    let graph = workspace_graph(&workspace_root());
    assert!(
        graph.len() >= 15,
        "expected workspace crates, found {}",
        graph.len()
    );
    assert!(
        !has_cycle(&graph),
        "workspace crate dependency cycle detected"
    );
}

#[test]
fn gateway_and_runtime_never_link_engine_or_app_crates() {
    let graph = workspace_graph(&workspace_root());
    let forbidden = [
        "quantrule-app",
        "quantrule-model",
        "quantrule-backtest",
        "quantrule-data",
        "quantrule-research",
        "quantrule-simulation",
    ];
    for service in ["quantrule-gateway", "quantrule-runtime"] {
        let deps = graph.get(service).expect("service crate");
        let linked: Vec<_> = deps
            .iter()
            .filter(|dep| forbidden.contains(&dep.as_str()))
            .collect();
        assert!(
            linked.is_empty(),
            "{service} links forbidden crates: {linked:?}"
        );
    }
    let data_engine = graph.get("quantrule-data").expect("data engine");
    assert!(
        !data_engine.iter().any(|dep| dep == "quantrule-model"
            || dep == "quantrule-backtest"
            || dep == "quantrule-app"),
        "data engine depends on a downstream crate"
    );
}
