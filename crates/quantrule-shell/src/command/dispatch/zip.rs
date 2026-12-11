//! Safe extraction of the stored chart archive.
//!
//! The gateway archive is a deterministic stored ZIP: no compression, fixed
//! timestamps, file entries only. The shell refuses absolute paths, `..`,
//! backslashes, directories, encrypted entries, and compression methods it does
//! not implement.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::RunError;

/// One extracted file.
pub(crate) struct Extracted {
    /// The relative name.
    pub(crate) name: String,
    /// The byte count.
    pub(crate) bytes: u64,
}

/// Extract a stored ZIP into `directory`.
pub(crate) fn extract(bytes: &[u8], directory: &Path) -> Result<Vec<Extracted>, RunError> {
    let end = find_end(bytes)
        .ok_or_else(|| RunError::Usage("the chart archive has no end record".to_owned()))?;
    let entries = u16::from_le_bytes([bytes[end + 10], bytes[end + 11]]) as usize;
    let central_size = u32::from_le_bytes([
        bytes[end + 12],
        bytes[end + 13],
        bytes[end + 14],
        bytes[end + 15],
    ]) as usize;
    let central_offset = u32::from_le_bytes([
        bytes[end + 16],
        bytes[end + 17],
        bytes[end + 18],
        bytes[end + 19],
    ]) as usize;
    if central_offset.saturating_add(central_size) > bytes.len() {
        return Err(RunError::Usage(
            "the chart archive central directory is truncated".to_owned(),
        ));
    }
    fs::create_dir_all(directory).map_err(|error| RunError::file(directory.display(), error))?;
    let mut cursor = central_offset;
    let mut files = Vec::with_capacity(entries);
    for _ in 0..entries {
        if cursor + 46 > bytes.len() || &bytes[cursor..cursor + 4] != b"PK\x01\x02" {
            return Err(RunError::Usage(
                "the chart archive central directory is invalid".to_owned(),
            ));
        }
        let flags = u16::from_le_bytes([bytes[cursor + 8], bytes[cursor + 9]]);
        let method = u16::from_le_bytes([bytes[cursor + 10], bytes[cursor + 11]]);
        let compressed = u32::from_le_bytes([
            bytes[cursor + 20],
            bytes[cursor + 21],
            bytes[cursor + 22],
            bytes[cursor + 23],
        ]) as usize;
        let uncompressed = u32::from_le_bytes([
            bytes[cursor + 24],
            bytes[cursor + 25],
            bytes[cursor + 26],
            bytes[cursor + 27],
        ]) as usize;
        let name_len = u16::from_le_bytes([bytes[cursor + 28], bytes[cursor + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[cursor + 30], bytes[cursor + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[cursor + 32], bytes[cursor + 33]]) as usize;
        let offset = u32::from_le_bytes([
            bytes[cursor + 42],
            bytes[cursor + 43],
            bytes[cursor + 44],
            bytes[cursor + 45],
        ]) as usize;
        let name_start = cursor + 46;
        let name_end = name_start + name_len;
        if name_end > bytes.len() {
            return Err(RunError::Usage(
                "the chart archive entry name is truncated".to_owned(),
            ));
        }
        let name = std::str::from_utf8(&bytes[name_start..name_end])
            .map_err(|_| RunError::Usage("the chart archive entry name is not UTF-8".to_owned()))?
            .to_owned();
        cursor = name_end + extra_len + comment_len;
        if flags & 1 != 0 {
            return Err(RunError::Usage(format!(
                "the chart archive entry {name} is encrypted"
            )));
        }
        if method != 0 {
            return Err(RunError::Usage(format!(
                "the chart archive entry {name} uses compression method {method}"
            )));
        }
        if compressed != uncompressed {
            return Err(RunError::Usage(format!(
                "the chart archive entry {name} has inconsistent sizes"
            )));
        }
        let safe = safe_relative(&name)?;
        if offset + 30 > bytes.len() || &bytes[offset..offset + 4] != b"PK\x03\x04" {
            return Err(RunError::Usage(format!(
                "the chart archive entry {name} has no local header"
            )));
        }
        let local_name_len = u16::from_le_bytes([bytes[offset + 26], bytes[offset + 27]]) as usize;
        let local_extra_len = u16::from_le_bytes([bytes[offset + 28], bytes[offset + 29]]) as usize;
        let data_start = offset + 30 + local_name_len + local_extra_len;
        let data_end = data_start + compressed;
        if data_end > bytes.len() {
            return Err(RunError::Usage(format!(
                "the chart archive entry {name} is truncated"
            )));
        }
        let target = safe
            .iter()
            .fold(directory.to_path_buf(), |path, segment| path.join(segment));
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| RunError::file(parent.display(), error))?;
        }
        fs::write(&target, &bytes[data_start..data_end])
            .map_err(|error| RunError::file(target.display(), error))?;
        files.push(Extracted {
            name,
            bytes: compressed as u64,
        });
    }
    Ok(files)
}

fn find_end(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 22 {
        return None;
    }
    let start = bytes.len().saturating_sub(22 + 65_535);
    (start..=bytes.len() - 22)
        .rev()
        .find(|index| &bytes[*index..*index + 4] == b"PK\x05\x06")
}

fn safe_relative(name: &str) -> Result<Vec<String>, RunError> {
    if name.contains('\\') || name.starts_with('/') || name.ends_with('/') {
        return Err(RunError::Usage(format!(
            "the chart archive entry {name} is not a safe file name"
        )));
    }
    let path = PathBuf::from(name);
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(RunError::Usage(format!(
            "the chart archive entry {name} escapes the target directory"
        )));
    }
    path.components()
        .map(|component| match component {
            Component::Normal(value) => value.to_str().map(str::to_owned).ok_or_else(|| {
                RunError::Usage(format!("the chart archive entry {name} is not UTF-8"))
            }),
            _ => Err(RunError::Usage(format!(
                "the chart archive entry {name} is not a relative file"
            ))),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::safe_relative;

    #[test]
    fn a_relative_name_is_accepted() {
        assert_eq!(
            safe_relative("equity.svg").expect("safe"),
            vec!["equity.svg"]
        );
        assert_eq!(safe_relative("charts/equity.svg").expect("safe").len(), 2);
    }

    #[test]
    fn traversal_and_absolute_names_are_refused() {
        assert!(safe_relative("../secret").is_err());
        assert!(safe_relative("/etc/passwd").is_err());
        assert!(safe_relative("charts\\equity.svg").is_err());
        assert!(safe_relative("charts/").is_err());
    }
}
