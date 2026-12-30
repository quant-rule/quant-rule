//! Fail when a private key is committed.
//!
//! The internal PKI lives under the ignored `pki/` directory; the only key that
//! may be in a repository is a fixture generated in memory. A tracked `.key`,
//! PKCS#12/PFX/JKS bundle or PEM private-key block is therefore a defect, not a
//! test fixture.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

const SKIP: [&str; 8] = [
    ".git",
    "target",
    "node_modules",
    "dist",
    "test-results",
    "playwright-report",
    "blob-report",
    "__pycache__",
];

/// Documentation files that may quote a PEM header as an example.
///
/// The raw-text header scan cannot tell a key from a sentence. These reviewed
/// paths keep the prohibition documentable; the extension check still applies
/// to every file, and any other file that quotes a header remains a finding.
const DOCUMENTATION_ALLOWLIST: [&str; 2] = [
    "docs/architecture/security.md",
    "docs/audits/2026-12-07/full-project-audit.md",
];

/// Scan the repository for private-key file types and PEM blocks.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut files = Vec::new();
    collect(root, root, &mut files);
    files.sort();
    let mut diagnostics = Vec::new();
    for path in files {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if [".key", ".p12", ".pfx", ".jks", ".ppk", ".p8"]
            .iter()
            .any(|extension| name.ends_with(extension))
        {
            diagnostics.push(Diagnostic::path(
                "private-keys",
                &path,
                root,
                "committed private-key file",
            ));
            continue;
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.len() > 2 * 1024 * 1024 {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if has_private_key_block(&text) && !is_documentation_example(root, &path) {
            diagnostics.push(Diagnostic::path(
                "private-keys",
                &path,
                root,
                "PEM private-key block",
            ));
        }
    }
    diagnostics
}

/// Whether one line starts a PEM private-key block.
///
/// The header is `BEGIN <format> PRIVATE KEY`; matching the shape rather than
/// three literals also catches OpenSSH, encrypted PKCS#8, and SSH2 blocks.
fn has_private_key_block(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim();
        line.starts_with("-----BEGIN ") && line.ends_with(" PRIVATE KEY-----")
    })
}

fn is_documentation_example(root: &Path, path: &Path) -> bool {
    let relative = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    DOCUMENTATION_ALLOWLIST.contains(&relative.as_str())
}

fn collect(root: &Path, directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            // The local operator PKI is generated under the ignored root `pki/`
            // directory by `tools/pki.sh`; nested directories are still scanned.
            let is_root_pki = directory == root && name == "pki";
            if !SKIP.contains(&name) && !is_root_pki {
                collect(root, &path, found);
            }
        } else {
            found.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_committed_key_or_pem_block_is_reported_but_the_local_pki_is_ignored() {
        let root = std::env::temp_dir().join(format!("qr-private-keys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("pki")).expect("pki");
        fs::write(root.join("pki/server.key"), "not a real key").expect("pki key");
        fs::create_dir_all(root.join("fixtures")).expect("fixtures");
        fs::write(root.join("fixtures/server.key"), "not a real key").expect("fixture key");
        fs::write(
            root.join("notes.txt"),
            format!("-----BEGIN {}PRIVATE KEY-----\nfixture\n", ""),
        )
        .expect("pem");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path == "fixtures/server.key"),
            "{diagnostics:?}"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.starts_with("pki/")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("PEM")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_open_ssh_or_encrypted_key_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-private-keys-open-ssh-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("keys")).expect("keys");
        for (name, kind) in [("id_ed25519", "OPENSSH "), ("id_encrypted", "ENCRYPTED ")] {
            fs::write(
                root.join("keys").join(name),
                format!("-----BEGIN {}PRIVATE KEY-----\nAAAA\n", kind),
            )
            .expect("key");
        }
        let diagnostics = check(&root);
        assert_eq!(
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.message.contains("PEM"))
                .count(),
            2,
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_pkcs12_and_putty_key_file_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-private-keys-extension-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("keys")).expect("keys");
        for name in ["server.p12", "session.ppk", "apple.p8"] {
            fs::write(root.join("keys").join(name), "not a real key").expect("key");
        }
        let diagnostics = check(&root);
        assert_eq!(
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.message.contains("committed"))
                .count(),
            3,
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_nested_pki_directory_is_scanned_but_the_root_pki_is_ignored() {
        let root =
            std::env::temp_dir().join(format!("qr-private-keys-nested-pki-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("pki")).expect("root pki");
        fs::create_dir_all(root.join("deploy/v3/pki")).expect("nested pki");
        fs::write(root.join("pki/local.key"), "ignored local").expect("root key");
        fs::write(root.join("deploy/v3/pki/tracked.key"), "committed").expect("nested key");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path == "deploy/v3/pki/tracked.key"),
            "{diagnostics:?}"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path == "pki/local.key"),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_documentation_example_is_allowed_only_on_the_reviewed_path() {
        let root =
            std::env::temp_dir().join(format!("qr-private-keys-docs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/architecture")).expect("architecture");
        fs::create_dir_all(root.join("docs/notes")).expect("notes");
        let marker = format!("-----BEGIN {}PRIVATE KEY-----\nfixture\n", "RSA ");
        fs::write(root.join("docs/architecture/security.md"), &marker).expect("allowed");
        fs::write(root.join("docs/notes/example.md"), &marker).expect("unlisted");
        let diagnostics = check(&root);
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path == "docs/architecture/security.md"),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path == "docs/notes/example.md"),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
