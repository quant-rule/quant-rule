//! Local container references to a worktree.
//!
//! A task worktree can disappear while a Compose stack created from it is still
//! registered with the local container runtime. The long-running containers keep
//! bind mounts into that checkout, so restarting them after the worktree is gone
//! fails. This module is the read-only probe behind the cleanup gate: it reports
//! every local container whose Compose project or bind mount points into the
//! worktree. A missing runtime is reported as unavailable, not as an error: a
//! host without Docker cannot have a local stack, and the file checks still
//! decide.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value, json};

/// The Compose project label. Its presence identifies a Compose container.
const LABEL_PROJECT: &str = "com.docker.compose.project";
/// The directory Compose used to resolve relative mounts.
const LABEL_WORKING_DIR: &str = "com.docker.compose.project.working_dir";
/// The Compose file or files used to create the project.
const LABEL_CONFIG_FILES: &str = "com.docker.compose.project.config_files";
/// The optional Compose environment file.
const LABEL_ENVIRONMENT_FILE: &str = "com.docker.compose.project.environment_file";
/// The explicit runtime override. The Makefile uses `COMPOSE` for the same
/// purpose; a single executable name is enough for a read-only inspect.
const RUNTIME_ENV: &str = "QR_CONTAINER_CLI";

/// The probe verdict for the local container runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    /// No container references the worktree.
    Clear,
    /// At least one container references the worktree.
    Blocker,
    /// The runtime is missing or unreachable; the probe proves nothing.
    Unavailable,
}

/// One container that references the worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ContainerRef {
    /// The container name without Docker's leading slash.
    pub name: String,
    /// The Compose project, when the container carries the label.
    pub project: Option<String>,
    /// The runtime state at the time of the probe.
    pub state: String,
    /// The label or mount that matched, as `kind:path`.
    pub reference: String,
}

/// The result of one container probe.
#[derive(Debug, Clone)]
pub(super) struct Audit {
    /// The verdict.
    pub status: Status,
    /// The runtime that answered, when one did.
    pub runtime: Option<String>,
    /// Why the runtime was unavailable, when it was.
    pub detail: Option<String>,
    /// The matching containers, sorted by name and reference.
    pub containers: Vec<ContainerRef>,
}

impl Audit {
    fn clear(runtime: &str) -> Self {
        Self {
            status: Status::Clear,
            runtime: Some(runtime.to_owned()),
            detail: None,
            containers: Vec::new(),
        }
    }

    fn unavailable(detail: impl Into<String>) -> Self {
        Self {
            status: Status::Unavailable,
            runtime: None,
            detail: Some(detail.into()),
            containers: Vec::new(),
        }
    }

    fn blocker(runtime: &str, containers: Vec<ContainerRef>) -> Self {
        Self {
            status: Status::Blocker,
            runtime: Some(runtime.to_owned()),
            detail: None,
            containers,
        }
    }

    /// Whether the probe found a container that references the worktree.
    pub(super) fn is_blocker(&self) -> bool {
        self.status == Status::Blocker
    }

    /// The JSON object published by `worktree check`.
    pub(super) fn to_json(&self) -> Value {
        let status = match self.status {
            Status::Clear => "clear",
            Status::Blocker => "blocker",
            Status::Unavailable => "unavailable",
        };
        let mut value = Map::new();
        value.insert("status".to_owned(), json!(status));
        if let Some(runtime) = &self.runtime {
            value.insert("runtime".to_owned(), json!(runtime));
        }
        if let Some(detail) = &self.detail {
            value.insert("detail".to_owned(), json!(detail));
        }
        let containers = self
            .containers
            .iter()
            .map(|container| {
                let mut item = Map::new();
                item.insert("name".to_owned(), json!(container.name));
                item.insert("project".to_owned(), json!(container.project));
                item.insert("state".to_owned(), json!(container.state));
                item.insert("reference".to_owned(), json!(container.reference));
                Value::Object(item)
            })
            .collect();
        value.insert("containers".to_owned(), Value::Array(containers));
        Value::Object(value)
    }

    #[cfg(test)]
    pub(super) fn clear_for_test() -> Self {
        Self {
            status: Status::Clear,
            runtime: None,
            detail: None,
            containers: Vec::new(),
        }
    }

    #[cfg(test)]
    pub(super) fn blocker_for_test(containers: Vec<ContainerRef>) -> Self {
        Self {
            status: Status::Blocker,
            runtime: Some("docker".to_owned()),
            detail: None,
            containers,
        }
    }
}

/// Probe the local runtime for containers that reference `worktree`.
pub(super) fn audit(worktree: &Path) -> Audit {
    let Some(runtime) = runtime() else {
        return Audit::unavailable("no docker or podman CLI found");
    };
    audit_with_runtime(worktree, &runtime)
}

/// Probe `runtime` directly. Tests use this to substitute a fake CLI.
fn audit_with_runtime(worktree: &Path, runtime: &str) -> Audit {
    let ids = match list(runtime) {
        Ok(ids) => ids,
        Err(detail) => return Audit::unavailable(detail),
    };
    if ids.is_empty() {
        return Audit::clear(runtime);
    }
    let worktree = canonical(worktree);
    let mut containers = Vec::new();
    for id in ids {
        let value = match inspect(runtime, &id) {
            Ok(value) => value,
            Err(detail) => return Audit::unavailable(detail),
        };
        if let Some(container) = matched(&value, &worktree) {
            containers.push(container);
        }
    }
    containers.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then(left.reference.cmp(&right.reference))
    });
    if containers.is_empty() {
        Audit::clear(runtime)
    } else {
        Audit::blocker(runtime, containers)
    }
}

fn runtime() -> Option<String> {
    if let Ok(value) = std::env::var(RUNTIME_ENV) {
        let value = value.trim();
        if !value.is_empty() {
            return Some(value.to_owned());
        }
    }
    for candidate in ["docker", "podman"] {
        if available(candidate) {
            return Some(candidate.to_owned());
        }
    }
    None
}

fn available(runtime: &str) -> bool {
    Command::new(runtime)
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn list(runtime: &str) -> Result<Vec<String>, String> {
    let output = Command::new(runtime)
        .args(["ps", "-aq"])
        .output()
        .map_err(|error| format!("{runtime} ps failed: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{runtime} ps failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut ids: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    ids.sort();
    Ok(ids)
}

fn inspect(runtime: &str, id: &str) -> Result<Value, String> {
    let output = Command::new(runtime)
        .args(["inspect", "--format", "{{json .}}", id])
        .output()
        .map_err(|error| format!("{runtime} inspect {id} failed: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{runtime} inspect {id} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("{runtime} inspect {id} returned invalid JSON: {error}"))
}

fn matched(value: &Value, worktree: &Path) -> Option<ContainerRef> {
    let name = value
        .get("Name")
        .and_then(Value::as_str)
        .map(|name| name.trim_start_matches('/').to_owned())
        .unwrap_or_else(|| "unknown".to_owned());
    let state = value
        .get("State")
        .and_then(|state| state.get("Status"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();
    let labels = value
        .get("Config")
        .and_then(|config| config.get("Labels"))
        .and_then(Value::as_object);
    let project = labels
        .and_then(|labels| labels.get(LABEL_PROJECT))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let mut references = Vec::new();
    if let Some(label) = labels {
        if let Some(directory) = label.get(LABEL_WORKING_DIR).and_then(Value::as_str)
            && under(directory, worktree)
        {
            references.push(format!("project:{directory}"));
        }
        if let Some(files) = label.get(LABEL_CONFIG_FILES).and_then(Value::as_str) {
            for file in files
                .split(',')
                .map(str::trim)
                .filter(|file| !file.is_empty())
            {
                if under(file, worktree) {
                    references.push(format!("config:{file}"));
                }
            }
        }
        if let Some(file) = label.get(LABEL_ENVIRONMENT_FILE).and_then(Value::as_str)
            && under(file, worktree)
        {
            references.push(format!("environment:{file}"));
        }
    }
    if let Some(mounts) = value.get("Mounts").and_then(Value::as_array) {
        for mount in mounts {
            if mount.get("Type").and_then(Value::as_str) != Some("bind") {
                continue;
            }
            if let Some(source) = mount.get("Source").and_then(Value::as_str)
                && under(source, worktree)
            {
                references.push(format!("mount:{source}"));
            }
        }
    }
    references.sort();
    references.dedup();
    let reference = references.into_iter().next()?;
    Some(ContainerRef {
        name,
        project,
        state,
        reference,
    })
}

fn under(candidate: &str, worktree: &Path) -> bool {
    let candidate = Path::new(candidate);
    if !candidate.is_absolute() {
        return false;
    }
    let candidate = canonical(candidate);
    if cfg!(windows) {
        // Docker Desktop returns host paths with a drive letter whose case can
        // differ from the canonical worktree path. Windows paths are
        // case-insensitive, so compare lowercased components.
        let candidate = candidate.to_string_lossy().to_ascii_lowercase();
        let worktree = worktree.to_string_lossy().to_ascii_lowercase();
        Path::new(&candidate).starts_with(Path::new(&worktree))
    } else {
        candidate.starts_with(worktree)
    }
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new(name: &str) -> Self {
            let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "qr-containers-{name}-{}-{unique}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("tree");
            Self(path)
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn worktree(name: &str) -> (TempRoot, PathBuf) {
        let root = TempRoot::new(name);
        let worktree = root.0.join("quant-rule--task");
        fs::create_dir_all(&worktree).expect("worktree");
        (root, worktree)
    }

    fn container(working_dir: Option<&str>, mounts: Value) -> Value {
        let labels = match working_dir {
            Some(directory) => json!({
                LABEL_PROJECT: "quantrule",
                LABEL_WORKING_DIR: directory,
            }),
            None => json!({ LABEL_PROJECT: "quantrule" }),
        };
        json!({
            "Name": "/quantrule-guard-1",
            "State": { "Status": "exited" },
            "Config": { "Labels": labels },
            "Mounts": mounts,
        })
    }

    #[test]
    fn a_project_directory_under_the_worktree_matches() {
        let (_root, worktree) = worktree("project");
        let value = container(Some(worktree.to_str().expect("path")), json!([]));
        let found = matched(&value, &worktree).expect("match");
        assert_eq!(found.name, "quantrule-guard-1");
        assert_eq!(found.project.as_deref(), Some("quantrule"));
        assert!(found.reference.starts_with("project:"));
    }

    #[test]
    fn a_sibling_worktree_does_not_match() {
        let (_root, worktree) = worktree("sibling");
        let sibling = format!("{}-2", worktree.to_str().expect("path"));
        let value = container(Some(&sibling), json!([]));
        assert!(matched(&value, &worktree).is_none());
    }

    #[test]
    fn a_bind_mount_under_the_worktree_matches() {
        let (_root, worktree) = worktree("mount");
        let source = worktree.join("deploy/rabbitmq/rabbitmq.conf");
        let value = container(
            None,
            json!([{
                "Type": "bind",
                "Source": source.to_str().expect("path"),
                "Destination": "/etc/rabbitmq/rabbitmq.conf",
            }]),
        );
        let found = matched(&value, &worktree).expect("match");
        assert!(found.reference.starts_with("mount:"));
    }

    #[test]
    fn a_volume_does_not_match() {
        let (_root, worktree) = worktree("volume");
        let value = container(
            None,
            json!([{
                "Type": "volume",
                "Source": "/var/lib/docker/volumes/quantrule_pgdata/_data",
            }]),
        );
        assert!(matched(&value, &worktree).is_none());
    }

    #[test]
    fn a_stopped_container_still_matches() {
        let (_root, worktree) = worktree("stopped");
        let value = container(Some(worktree.to_str().expect("path")), json!([]));
        assert_eq!(
            value["State"]["Status"].as_str(),
            Some("exited"),
            "the fixture is stopped"
        );
        assert!(matched(&value, &worktree).is_some());
    }

    #[test]
    fn the_json_is_deterministic() {
        let (_root, worktree) = worktree("json");
        let value = container(Some(worktree.to_str().expect("path")), json!([]));
        let found = matched(&value, &worktree).expect("match");
        let audit = Audit::blocker("docker", vec![found]);
        let first = audit.to_json();
        let second = audit.to_json();
        assert_eq!(first, second);
        assert_eq!(first["status"], "blocker");
        assert_eq!(first["runtime"], "docker");
        assert_eq!(first["containers"][0]["name"], "quantrule-guard-1");
    }

    #[test]
    fn an_unavailable_runtime_is_not_an_error() {
        let (_root, worktree) = worktree("unavailable");
        let audit = audit_with_runtime(&worktree, "/nonexistent/qr-container-runtime");
        assert_eq!(audit.status, Status::Unavailable);
        assert!(audit.detail.is_some());
    }

    #[cfg(unix)]
    #[test]
    fn a_fake_runtime_reports_the_container() {
        use std::os::unix::fs::PermissionsExt;

        let (_root, worktree) = worktree("fake");
        let script = worktree.join("fake-runtime");
        let value = container(Some(worktree.to_str().expect("path")), json!([]));
        let body = format!(
            "#!/bin/sh\n\
             if [ \"$1\" = \"ps\" ]; then\n\
               printf 'one\\n'\n\
               exit 0\n\
             fi\n\
             if [ \"$1\" = \"inspect\" ]; then\n\
               cat <<'JSON'\n{}\nJSON\n\
               exit 0\n\
             fi\n\
             exit 1\n",
            serde_json::to_string(&value).expect("json")
        );
        fs::write(&script, body).expect("script");
        let mut permissions = fs::metadata(&script).expect("metadata").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).expect("permissions");
        let audit = audit_with_runtime(&worktree, script.to_str().expect("path"));
        assert_eq!(audit.status, Status::Blocker);
        assert_eq!(audit.containers.len(), 1);
        assert_eq!(audit.containers[0].name, "quantrule-guard-1");
    }
}
