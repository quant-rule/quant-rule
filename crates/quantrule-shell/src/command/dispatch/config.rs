//! The configuration command handlers.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

pub(super) fn config_list(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/catalog/configs")?;
    let rows: Vec<quantrule_api::ConfigSummary> = decode_json!(
        Vec<quantrule_api::ConfigSummary>,
        response,
        "/catalog/configs"
    );
    output::emit(globals.json, json_view!(&rows), stdout, |writer| {
        output::config_list(writer, &rows)
    })
}

pub(super) fn config_inspect(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    config_id: &str,
) -> Result<(), RunError> {
    let path = format!("/catalog/configs/{}", crate::client::encode(config_id));
    let response = client.get(&path)?;
    let detail: quantrule_api::ConfigDetail =
        decode_json!(quantrule_api::ConfigDetail, response, &path);
    output::emit(globals.json, json_view!(&detail), stdout, |writer| {
        output::config_detail(writer, &detail)
    })
}

pub(super) fn config_upload(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    directory: &Path,
    name: Option<&str>,
) -> Result<(), RunError> {
    let files = read_bundle(directory)?;
    let name = name
        .map(str::to_owned)
        .or_else(|| {
            directory
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| String::from("config"));
    let request = quantrule_api::UploadConfigRequest { name, files };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the config bundle", error))?;
    let response = client.post_json("/catalog/configs", &body)?;
    let summary: quantrule_api::ConfigSummary =
        decode_json!(quantrule_api::ConfigSummary, response, "/catalog/configs");
    output::emit(globals.json, json_view!(&summary), stdout, |writer| {
        output::config_record(writer, &summary)
    })
}

fn read_bundle(root: &Path) -> Result<BTreeMap<String, String>, RunError> {
    let mut files = BTreeMap::new();
    let mut total = 0usize;
    walk(root, root, &mut files, &mut total)?;
    if !files.contains_key("run.json") {
        return Err(RunError::Usage(String::from(
            "a config bundle must contain run.json",
        )));
    }
    Ok(files)
}

fn walk(
    root: &Path,
    directory: &Path,
    files: &mut BTreeMap<String, String>,
    total: &mut usize,
) -> Result<(), RunError> {
    let entries =
        std::fs::read_dir(directory).map_err(|error| RunError::file(directory.display(), error))?;
    for entry in entries {
        let entry = entry.map_err(|error| RunError::file(directory.display(), error))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| RunError::file(path.display(), error))?;
        if kind.is_symlink() {
            return Err(RunError::Usage(format!(
                "{} is a symlink; a config bundle contains regular files",
                path.display()
            )));
        }
        if kind.is_dir() {
            walk(root, &path, files, total)?;
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|_| RunError::Usage(String::from("a config path is outside the directory")))?;
        let name = relative.to_string_lossy().replace('\\', "/");
        if name.is_empty() {
            return Err(RunError::Usage(String::from("a config file has no name")));
        }
        let body = std::fs::read_to_string(&path)
            .map_err(|error| RunError::file(path.display(), error))?;
        *total = total.saturating_add(body.len());
        if files.len() >= 32 || *total > 4 * 1024 * 1024 {
            return Err(RunError::Usage(String::from(
                "a config bundle holds at most 32 files and 4 MiB",
            )));
        }
        files.insert(name, body);
    }
    Ok(())
}

pub(super) fn config_show(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    config_id: &str,
) -> Result<(), RunError> {
    let response = client.get("/catalog/configs")?;
    let rows: Vec<quantrule_api::ConfigSummary> = decode_json!(
        Vec<quantrule_api::ConfigSummary>,
        response,
        "/catalog/configs"
    );
    let config = rows
        .iter()
        .find(|row| row.config_id == config_id)
        .ok_or_else(|| RunError::Api {
            code: String::from("config.invalid"),
            message: format!("config {config_id} is unknown in this profile"),
        })?;
    output::emit(globals.json, json_view!(config), stdout, |writer| {
        output::config_record(writer, config)
    })
}
