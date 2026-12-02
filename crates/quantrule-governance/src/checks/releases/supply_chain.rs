//! Supply-chain evidence checks for a release note at or after v1.5.10.

use std::path::Path;

use crate::report::Diagnostic;

use super::tag_at_or_after;

pub(super) fn check_supply_chain(
    path: &Path,
    root: &Path,
    text: &str,
    tag: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let final_note = text
        .lines()
        .find_map(|line| line.strip_prefix("- Status:").map(str::trim))
        .is_none_or(|status| status.to_ascii_lowercase().contains("released"));
    let boundary_note = tag_at_or_after(tag, "v1.6.3");
    let image = line_value(text, "- Image:");
    match image {
        None => diagnostics.push(Diagnostic::path(
            "releases",
            path,
            root,
            "missing '- Image:' line for a release at or after v1.5.10",
        )),
        Some(value) if value == "pending" && !final_note => {}
        Some(value) if !value.contains('/') || !(value.contains(':') || value.contains('@')) => {
            diagnostics.push(Diagnostic::path(
                "releases",
                path,
                root,
                "'- Image:' must name a registry/repository and tag or digest",
            ));
        }
        Some(_) => {}
    }
    let digest = line_value(text, "- Image digest:");
    match digest {
        None => diagnostics.push(Diagnostic::path(
            "releases",
            path,
            root,
            "missing '- Image digest: sha256:<64 lowercase hex>' line",
        )),
        Some(value) if value == "pending" && !final_note => {}
        Some(value) if !is_digest(value) => diagnostics.push(Diagnostic::path(
            "releases",
            path,
            root,
            "'- Image digest:' must be sha256:<64 lowercase hex>",
        )),
        Some(_) => {}
    }
    for (field, kind) in [
        ("- Image signature:", "cosign signature"),
        ("- SBOM:", "SBOM"),
        ("- CVE scan:", "CVE scan"),
    ] {
        let Some(value) = line_value(text, field) else {
            diagnostics.push(Diagnostic::path(
                "releases",
                path,
                root,
                format!("missing '{field}' line for a release at or after v1.5.10"),
            ));
            continue;
        };
        if field == "- Image signature:" && boundary_note {
            let lower = value.to_ascii_lowercase();
            if is_pending(value) {
                diagnostics.push(Diagnostic::path(
                    "releases",
                    path,
                    root,
                    "an image signature is not offered at or after v1.6.3; write 'none (ADR-PC-001)'",
                ));
            } else if !lower.starts_with("none") || !value.contains("ADR-PC-001") {
                diagnostics.push(Diagnostic::path(
                    "releases",
                    path,
                    root,
                    "the v1.6.3 image signature must be 'none (ADR-PC-001)'",
                ));
            }
            continue;
        }
        if is_pending(value) {
            if final_note {
                diagnostics.push(Diagnostic::path(
                    "releases",
                    path,
                    root,
                    format!("{kind} is pending in a Status: Released note"),
                ));
            }
            continue;
        }
        match field {
            "- Image signature:" if !value.contains("cosign") || find_digest(value).is_none() => {
                diagnostics.push(Diagnostic::path(
                    "releases",
                    path,
                    root,
                    "the image signature must name cosign and sha256:<64 lowercase hex>",
                ));
            }
            "- SBOM:" if !value.contains(".spdx.json") || find_digest(value).is_none() => {
                diagnostics.push(Diagnostic::path(
                    "releases",
                    path,
                    root,
                    "the SBOM must name a .spdx.json asset and sha256:<64 lowercase hex>",
                ));
            }
            "- CVE scan:" if find_digest(value).is_none() => {
                diagnostics.push(Diagnostic::path(
                    "releases",
                    path,
                    root,
                    "the CVE scan must name sha256:<64 lowercase hex>",
                ));
            }
            _ => {}
        }
    }
}

fn line_value<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(prefix).map(str::trim))
}

fn is_digest(value: &str) -> bool {
    let value = value.trim().trim_matches('`').trim();
    find_digest(value).is_some_and(|digest| digest == value)
}

fn find_digest(value: &str) -> Option<&str> {
    let start = value.find("sha256:")?;
    let rest = &value[start + 7..];
    if rest.len() < 64 || !rest.as_bytes()[..64].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    if rest.as_bytes()[..64]
        .iter()
        .any(|byte| byte.is_ascii_uppercase())
    {
        return None;
    }
    if rest.as_bytes().get(64).is_some_and(u8::is_ascii_hexdigit) {
        return None;
    }
    Some(&value[start..start + 7 + 64])
}

fn is_pending(value: &str) -> bool {
    value.to_ascii_lowercase().starts_with("pending")
}
