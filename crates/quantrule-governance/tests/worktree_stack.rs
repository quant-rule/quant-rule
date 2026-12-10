//! CLI regression test for the container-aware worktree cleanup gate.
//!
//! The test uses a fake container runtime through `QR_CONTAINER_CLI`, so it
//! proves the command wiring without a live Docker or Podman daemon.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempRoot(PathBuf);

impl TempRoot {
    fn new(name: &str) -> Self {
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "qr-worktree-stack-{name}-{}-{unique}",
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

fn git(directory: &Path, arguments: &[&str]) -> Output {
    let output = Command::new("git")
        .arg("-C")
        .arg(directory)
        .args(arguments)
        .output()
        .expect("git");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn repo(root: &Path) -> PathBuf {
    let repo = root.join("repo");
    fs::create_dir(&repo).expect("repo");
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Test"]);
    fs::write(repo.join("README.md"), "repo\n").expect("readme");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "init"]);
    repo
}

fn worktree(repo: &Path, root: &Path) -> PathBuf {
    let worktree = root.join("worktree");
    git(
        repo,
        &[
            "worktree",
            "add",
            "-b",
            "feat/task",
            worktree.to_str().expect("path"),
            "main",
        ],
    );
    worktree
}

fn script(root: &Path, name: &str, body: &str) -> PathBuf {
    let path = root.join(name);
    fs::write(&path, body).expect("script");
    let mut permissions = fs::metadata(&path).expect("metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&path, permissions).expect("permissions");
    path
}

fn container_script(root: &Path, worktree: &Path) -> PathBuf {
    let fixture = json!({
        "Name": "/quantrule-rabbitmq-1",
        "State": { "Status": "exited" },
        "Config": {
            "Labels": {
                "com.docker.compose.project": "quantrule",
                "com.docker.compose.project.working_dir": worktree.to_str().expect("path"),
            }
        },
        "Mounts": [],
    });
    let body = format!(
        "#!/bin/sh\n\
         if [ \"$1\" = \"ps\" ]; then\n\
           printf 'guard\\n'\n\
           exit 0\n\
         fi\n\
         if [ \"$1\" = \"inspect\" ]; then\n\
           cat <<'JSON'\n{}\nJSON\n\
           exit 0\n\
         fi\n\
         exit 1\n",
        serde_json::to_string(&fixture).expect("json")
    );
    script(root, "container-runtime", &body)
}

fn silent_script(root: &Path) -> PathBuf {
    script(
        root,
        "silent-runtime",
        "#!/bin/sh\nif [ \"$1\" = \"ps\" ]; then exit 0; fi\nexit 1\n",
    )
}

fn check(worktree: &Path, runtime: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qr-governance"))
        .args(["worktree", "check", worktree.to_str().expect("worktree")])
        .env("QR_CONTAINER_CLI", runtime)
        .output()
        .expect("check")
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("check JSON")
}

fn remove(worktree: &Path, root: &Path, runtime: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qr-governance"))
        .args([
            "worktree",
            "remove",
            worktree.to_str().expect("worktree"),
            "--branch",
            "feat/task",
            "--archive-root",
            root.join("archive").to_str().expect("archive"),
            "--yes",
        ])
        .env("QR_CONTAINER_CLI", runtime)
        .output()
        .expect("remove")
}

#[test]
fn a_container_referencing_the_worktree_blocks_removal() {
    let root = TempRoot::new("blocker");
    let repo = repo(&root.0);
    let worktree = worktree(&repo, &root.0);
    let runtime = container_script(&root.0, &worktree);

    let output = check(&worktree, &runtime);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let value = json(&output);
    assert_eq!(value["status"], "blocker");
    assert_eq!(value["docker"]["status"], "blocker");
    assert_eq!(
        value["docker"]["containers"][0]["name"],
        "quantrule-rabbitmq-1"
    );

    let output = remove(&worktree, &root.0, &runtime);
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("local containers reference this worktree")
    );
    assert!(worktree.is_dir(), "the blocked worktree is preserved");
}

#[test]
fn a_silent_runtime_keeps_the_worktree_check_clean() {
    let root = TempRoot::new("clean");
    let repo = repo(&root.0);
    let worktree = worktree(&repo, &root.0);
    let runtime = silent_script(&root.0);

    let output = check(&worktree, &runtime);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let value = json(&output);
    assert_eq!(value["status"], "clean");
    assert_eq!(value["docker"]["status"], "clear");
}
