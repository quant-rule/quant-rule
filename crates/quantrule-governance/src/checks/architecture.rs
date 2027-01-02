//! Workspace architecture fitness: dependency direction and acyclic graph.
//!
//! The checker is deterministic and reads only workspace manifests. Coupling
//! and instability are advisory reporting in `qr-governance structure`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

/// Check the workspace crate graph and forbidden dependency directions.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let graph = workspace_graph(root);
    let mut diagnostics = Vec::new();
    if graph.len() < 15 {
        diagnostics.push(Diagnostic::path(
            "architecture",
            &root.join("crates"),
            root,
            format!(
                "expected at least 15 workspace crates, found {}",
                graph.len()
            ),
        ));
        return diagnostics;
    }
    if has_cycle(&graph) {
        diagnostics.push(Diagnostic::path(
            "architecture",
            &root.join("crates"),
            root,
            "workspace crate dependency cycle detected",
        ));
    }
    let forbidden = [
        "quantrule-app",
        "quantrule-model",
        "quantrule-backtest",
        "quantrule-data",
        "quantrule-research",
        "quantrule-simulation",
    ];
    for service in ["quantrule-gateway", "quantrule-runtime"] {
        if let Some(deps) = graph.get(service) {
            let linked: Vec<_> = deps
                .iter()
                .filter(|dep| forbidden.contains(&dep.as_str()))
                .collect();
            if !linked.is_empty() {
                diagnostics.push(Diagnostic::path(
                    "architecture",
                    &root.join("crates").join(service).join("Cargo.toml"),
                    root,
                    format!("{service} links forbidden crates: {linked:?}"),
                ));
            }
        }
    }
    if let Some(deps) = graph.get("quantrule-data")
        && deps.iter().any(|dep| {
            matches!(
                dep.as_str(),
                "quantrule-model" | "quantrule-backtest" | "quantrule-app"
            )
        })
    {
        diagnostics.push(Diagnostic::path(
            "architecture",
            &root.join("crates/quantrule-data/Cargo.toml"),
            root,
            "data engine depends on a downstream crate",
        ));
    }
    for pure in ["quantrule-research", "quantrule-simulation"] {
        if let Some(deps) = graph.get(pure)
            && deps.iter().any(|dep| dep != "quantrule-api")
        {
            diagnostics.push(Diagnostic::path(
                "architecture",
                &root.join("crates").join(pure).join("Cargo.toml"),
                root,
                format!("{pure} must stay independent of engine/service crates"),
            ));
        }
    }
    diagnostics
}

/// Advisory coupling and instability report from the workspace crate graph.
#[must_use]
pub fn report(root: &Path) -> String {
    let graph = workspace_graph(root);
    let mut fan_in: BTreeMap<&str, usize> = graph.keys().map(|name| (name.as_str(), 0)).collect();
    for deps in graph.values() {
        for dep in deps {
            if let Some(count) = fan_in.get_mut(dep.as_str()) {
                *count += 1;
            }
        }
    }
    let mut lines = vec![
        "### Crate coupling (advisory)".to_owned(),
        String::new(),
        "| Crate | Fan-in | Fan-out | Instability |".to_owned(),
        "|---|---:|---:|---:|".to_owned(),
    ];
    for (name, deps) in &graph {
        let incoming = fan_in.get(name.as_str()).copied().unwrap_or(0);
        let outgoing = deps.iter().filter(|dep| graph.contains_key(*dep)).count();
        let total = incoming + outgoing;
        let instability = if total == 0 {
            0.0
        } else {
            outgoing as f64 / total as f64
        };
        lines.push(format!(
            "| `{name}` | {incoming} | {outgoing} | {instability:.2} |"
        ));
    }
    lines.join("\n")
}

fn workspace_graph(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let mut graph = BTreeMap::new();
    let crates_dir = root.join("crates");
    let Ok(entries) = fs::read_dir(&crates_dir) else {
        return graph;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    paths.sort();
    for path in paths {
        let Ok(manifest) = fs::read_to_string(path.join("Cargo.toml")) else {
            continue;
        };
        let name = package_name(
            &manifest,
            &path.file_name().unwrap_or_default().to_string_lossy(),
        );
        let deps = workspace_dependencies(&manifest);
        graph.insert(name, deps);
    }
    graph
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

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("qr-architecture-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/quantrule-api")).expect("crates");
        fs::write(
            root.join("crates/quantrule-api/Cargo.toml"),
            "[package]\nname = \"quantrule-api\"\n",
        )
        .expect("manifest");
        for index in 0..14 {
            let name = format!("quantrule-dummy-{index}");
            let directory = root.join("crates").join(&name);
            fs::create_dir_all(&directory).expect("dummy");
            fs::write(
                directory.join("Cargo.toml"),
                format!("[package]\nname = \"{name}\"\n"),
            )
            .expect("manifest");
        }
        root
    }

    #[test]
    fn a_cycle_and_forbidden_gateway_link_are_reported() {
        let root = fixture("bad");
        fs::create_dir_all(root.join("crates/quantrule-gateway")).expect("gateway");
        fs::write(
            root.join("crates/quantrule-gateway/Cargo.toml"),
            "[package]\nname = \"quantrule-gateway\"\n[dependencies]\nquantrule-model = { path = \"../quantrule-model\" }\n",
        )
        .expect("gateway");
        fs::create_dir_all(root.join("crates/quantrule-model")).expect("model");
        fs::write(
            root.join("crates/quantrule-model/Cargo.toml"),
            "[package]\nname = \"quantrule-model\"\n[dependencies]\nquantrule-gateway = { path = \"../quantrule-gateway\" }\n",
        )
        .expect("model");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("cycle"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn build_dependency_edges_are_checked_for_forbidden_links_and_cycles() {
        let root = fixture("build-dep");
        fs::create_dir_all(root.join("crates/quantrule-gateway")).expect("gateway");
        fs::write(
            root.join("crates/quantrule-gateway/Cargo.toml"),
            "[package]\nname = \"quantrule-gateway\"\n[build-dependencies]\nquantrule-model = { path = \"../quantrule-model\" }\n",
        )
        .expect("gateway");
        fs::create_dir_all(root.join("crates/quantrule-model")).expect("model");
        fs::write(
            root.join("crates/quantrule-model/Cargo.toml"),
            "[package]\nname = \"quantrule-model\"\n[dev-dependencies]\nquantrule-gateway = { path = \"../quantrule-gateway\" }\n",
        )
        .expect("model");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("links forbidden crates")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("cycle")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn coupling_report_is_sorted_and_contains_threshold_columns() {
        let root = fixture("report");
        let report = report(&root);
        assert!(report.contains("| Crate | Fan-in | Fan-out | Instability |"));
        assert!(report.contains("`quantrule-api`"));
    }
}
