//! Generate the client label table from the model registry.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use serde_json::Value;

const CODE_MAPS: [(&str, &str); 27] = [
    ("MACD_STATES", "macd_states"),
    ("MACD_HISTOGRAM_STATES", "macd_histogram_states"),
    ("ADX_REGIMES", "adx_regimes"),
    ("ADX_SLOPES", "adx_slopes"),
    ("DI_STATES", "di_states"),
    ("RVOL_REGIMES", "rvol_regimes"),
    ("VOL_REGIMES", "vol_regimes"),
    ("STRUCTURE_STATES", "structure_states"),
    ("LEG_DIRECTIONS", "leg_directions"),
    ("EVENT_TYPES", "event_types"),
    ("LEVEL_SUBTYPES", "level_subtypes"),
    ("DIVERGENCE_SUBTYPES", "divergence_subtypes"),
    ("SIGNAL_SUBTYPES", "signal_subtypes"),
    ("SOURCES", "sources"),
    ("ROLES", "roles"),
    ("SCALES", "scales"),
    ("TARGET_BASES", "target_bases"),
    ("LIFECYCLES", "lifecycles"),
    ("STAGES", "stages"),
    ("UNAVAILABLE_REASONS", "unavailable_reasons"),
    ("ELPM_UNAVAILABLE_REASONS", "elpm_unavailable_reasons"),
    ("ELPM_DISTRIBUTION_COVERAGE", "elpm_distribution_coverage"),
    ("ELPM_SIDES", "elpm_sides"),
    ("EMA_STACK_STATES", "ema_stack_states"),
    ("RSI_ZONES", "rsi_zones"),
    ("ATR_BUCKETS", "atr_buckets"),
    ("FIB_LEG_STATES", "fib_leg_states"),
];

/// The generated shell label table, consumed by human shell output.
pub const SHELL_PATH: &str = "crates/quantrule-shell/src/output/labels_generated.rs";

const SHELL_CODE_MAPS: [(&str, &str); 3] = [
    ("elpm_unavailable_reason_label", "elpm_unavailable_reasons"),
    (
        "elpm_distribution_coverage_label",
        "elpm_distribution_coverage",
    ),
    ("elpm_side_label", "elpm_sides"),
];

const SHELL_SIGNED_CODE_MAPS: [(&str, &str); 13] = [
    ("macd_state_label", "macd_states"),
    ("macd_histogram_state_label", "macd_histogram_states"),
    ("adx_regime_label", "adx_regimes"),
    ("adx_slope_label", "adx_slopes"),
    ("di_state_label", "di_states"),
    ("rvol_regime_label", "rvol_regimes"),
    ("vol_regime_label", "vol_regimes"),
    ("structure_state_label", "structure_states"),
    ("leg_direction_label", "leg_directions"),
    ("ema_stack_label", "ema_stack_states"),
    ("rsi_zone_label", "rsi_zones"),
    ("atr_bucket_label", "atr_buckets"),
    ("fib_leg_state_label", "fib_leg_states"),
];

/// Run `qr-governance labels`.
///
/// Usage:
///
/// ```text
/// qr-governance labels generate [--write] [--root <path>]
/// ```
#[must_use]
pub fn run(args: &[String]) -> ExitCode {
    match execute(args) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn execute(args: &[String]) -> Result<u8, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err("labels needs generate".to_owned());
    };
    if command != "generate" {
        return Err(format!("unknown labels command {command}"));
    }
    let mut write = false;
    let mut root = Path::new(".").to_path_buf();
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--write" => write = true,
            "--root" => {
                index += 1;
                root = Path::new(
                    args.get(index)
                        .ok_or_else(|| "--root needs a path".to_owned())?,
                )
                .to_path_buf();
            }
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    let registry = load(&root.join("docs/registry/indicators.json"))?;
    let expected = render(&registry)?;
    let shell_expected = render_shell(&registry)?;
    let output = root.join("apps/web/src/lib/labels.generated.ts");
    let shell_output = root.join(SHELL_PATH);
    if write {
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&output, expected)
            .map_err(|error| format!("cannot write {}: {error}", output.display()))?;
        println!("wrote apps/web/src/lib/labels.generated.ts");
        if let Some(parent) = shell_output.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&shell_output, shell_expected)
            .map_err(|error| format!("cannot write {}: {error}", shell_output.display()))?;
        println!("wrote {SHELL_PATH}");
        return Ok(0);
    }
    let mut stale = false;
    if !output.is_file() {
        eprintln!("error: apps/web/src/lib/labels.generated.ts is missing");
        stale = true;
    } else {
        let actual = fs::read_to_string(&output)
            .map_err(|error| format!("cannot read {}: {error}", output.display()))?;
        if actual != expected {
            eprintln!(
                "error: apps/web/src/lib/labels.generated.ts is stale; run `qr-governance labels generate --write`"
            );
            if let Some(line) = expected
                .lines()
                .zip(actual.lines())
                .position(|(want, have)| want != have)
            {
                eprintln!("  first difference at line {}", line + 1);
                eprintln!(
                    "  expected: {}",
                    expected.lines().nth(line).unwrap_or_default()
                );
                eprintln!(
                    "  found:    {}",
                    actual.lines().nth(line).unwrap_or_default()
                );
            }
            stale = true;
        }
    }
    if !shell_output.is_file() {
        eprintln!("error: {SHELL_PATH} is missing");
        stale = true;
    } else {
        let actual = fs::read_to_string(&shell_output)
            .map_err(|error| format!("cannot read {}: {error}", shell_output.display()))?;
        if actual != shell_expected {
            eprintln!("error: {SHELL_PATH} is stale; run `qr-governance labels generate --write`");
            stale = true;
        }
    }
    if stale {
        return Ok(1);
    }
    println!("labels ok: the generated client tables match the registry");
    Ok(0)
}

fn load(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot parse {}: {error}", path.display()))
}

pub(crate) fn render(registry: &Value) -> Result<String, String> {
    let codes = registry
        .get("codes")
        .and_then(Value::as_object)
        .ok_or_else(|| "the registry has no codes object".to_owned())?;
    let events = registry
        .get("events")
        .and_then(Value::as_array)
        .ok_or_else(|| "the registry has no events array".to_owned())?;
    let indicators = registry
        .get("indicators")
        .and_then(Value::as_array)
        .ok_or_else(|| "the registry has no indicators array".to_owned())?;
    let mut blocks = vec![
        "// Generated by qr-governance labels generate from docs/registry/indicators.json."
            .to_owned(),
        "// Do not edit by hand; run `qr-governance labels generate --write`.".to_owned(),
        String::new(),
    ];
    for (name, key) in CODE_MAPS {
        let values = codes
            .get(key)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("the registry has no {key} code map"))?;
        let mut labels = std::collections::BTreeMap::new();
        for (raw_code, label) in values {
            let code = raw_code
                .parse::<i64>()
                .map_err(|_| format!("{key} has a non-integer code {raw_code}"))?;
            let label = label
                .as_str()
                .ok_or_else(|| format!("{key} code {raw_code} has no label"))?;
            labels.insert(code, label.to_owned());
        }
        blocks.push(block(name, &labels));
        blocks.push(String::new());
    }
    blocks.push(block("EVENTS", &labelled(events, "id")?));
    blocks.push(String::new());
    blocks.push(block("INDICATORS", &labelled(indicators, "name")?));
    blocks.push(String::new());
    blocks.push(
        concat!(
            "export function unknownCode(code: number): string {\n",
            "  return `unknown(${code})`;\n",
            "}\n",
            "\n",
            "export function codeLabel(\n",
            "  table: Readonly<Record<number, string>>,\n",
            "  code: number | null | undefined,\n",
            "): string {\n",
            "  if (code === null || code === undefined) return \"—\";\n",
            "  return table[code] ?? unknownCode(code);\n",
            "}",
        )
        .to_owned(),
    );
    let mut text = blocks.join("\n");
    while text.ends_with('\n') {
        text.pop();
    }
    text.push('\n');
    Ok(text)
}

/// Render the shell label table from the registry.
pub(crate) fn render_shell(registry: &Value) -> Result<String, String> {
    let codes = registry
        .get("codes")
        .and_then(Value::as_object)
        .ok_or_else(|| "the registry has no codes object".to_owned())?;
    let mut out = String::from(concat!(
        "//! Generated by qr-governance labels generate from docs/registry/indicators.json.\n",
        "//! Do not edit by hand; run `qr-governance labels generate --write`.\n",
        "\n",
        "/// Format a registered code label; an unregistered code renders as `unknown(<code>)`.\n",
        "pub(crate) fn unknown_code_label(label: &str, code: impl std::fmt::Display) -> String {\n",
        "    if label == \"unknown\" {\n",
        "        format!(\"unknown({code})\")\n",
        "    } else {\n",
        "        label.to_owned()\n",
        "    }\n",
        "}\n",
    ));
    for (function, key) in SHELL_CODE_MAPS {
        let values = codes
            .get(key)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("the registry has no {key} code map"))?;
        let mut labels = std::collections::BTreeMap::new();
        for (raw_code, label) in values {
            let code = raw_code
                .parse::<u8>()
                .map_err(|_| format!("{key} has a non-integer code {raw_code}"))?;
            let label = label
                .as_str()
                .ok_or_else(|| format!("{key} code {raw_code} has no label"))?;
            labels.insert(code, label.to_owned());
        }
        out.push('\n');
        out.push_str(&format!(
            "/// Maps the registered `{key}` code to its word.\n\
             #[allow(dead_code)] // generated for the full registry; not every code map is rendered on every screen.\n\
             pub(crate) fn {function}(code: u8) -> &'static str {{\n    match code {{\n"
        ));
        for (code, label) in labels {
            out.push_str(&format!(
                "        {code} => {},\n",
                serde_json::to_string(&label).map_err(|error| error.to_string())?
            ));
        }
        out.push_str("        _ => \"unknown\",\n    }\n}\n");
    }
    for (function, key) in SHELL_SIGNED_CODE_MAPS {
        let values = codes
            .get(key)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("the registry has no {key} code map"))?;
        let mut labels = std::collections::BTreeMap::new();
        for (raw_code, label) in values {
            let code = raw_code
                .parse::<i32>()
                .map_err(|_| format!("{key} has a non-integer code {raw_code}"))?;
            let label = label
                .as_str()
                .ok_or_else(|| format!("{key} code {raw_code} has no label"))?;
            labels.insert(code, label.to_owned());
        }
        out.push('\n');
        out.push_str(&format!(
            "/// Maps the registered `{key}` code to its word.\n\
             #[allow(dead_code)] // generated for the full registry; not every code map is rendered on every screen.\n\
             pub(crate) fn {function}(code: i32) -> &'static str {{\n    match code {{\n"
        ));
        for (code, label) in labels {
            out.push_str(&format!(
                "        {code} => {},\n",
                serde_json::to_string(&label).map_err(|error| error.to_string())?
            ));
        }
        out.push_str("        _ => \"unknown\",\n    }\n}\n");
    }
    Ok(out)
}

fn labelled(
    entries: &[Value],
    field: &str,
) -> Result<std::collections::BTreeMap<i64, String>, String> {
    let mut labels = std::collections::BTreeMap::new();
    for entry in entries {
        let code = entry
            .get("code")
            .and_then(Value::as_i64)
            .ok_or_else(|| format!("an entry has no integer code or {field}"))?;
        let label = entry
            .get(field)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("an entry has no integer code or {field}"))?;
        if labels.insert(code, label.to_owned()).is_some() {
            return Err(format!("code {code} is assigned twice"));
        }
    }
    Ok(labels)
}

fn block(name: &str, labels: &std::collections::BTreeMap<i64, String>) -> String {
    let mut lines = vec![format!(
        "export const {name}: Readonly<Record<number, string>> = {{"
    )];
    for (code, label) in labels {
        let key = if *code < 0 {
            format!("\"{code}\"")
        } else {
            code.to_string()
        };
        lines.push(format!(
            "  {key}: {},",
            serde_json::to_string(label).unwrap_or_default()
        ));
    }
    lines.push("};".to_owned());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_sorted_by_code() {
        let mut labels = std::collections::BTreeMap::new();
        labels.insert(10, "ten".to_owned());
        labels.insert(2, "two".to_owned());
        assert_eq!(
            block("X", &labels),
            "export const X: Readonly<Record<number, string>> = {\n  2: \"two\",\n  10: \"ten\",\n};"
        );
    }
}
