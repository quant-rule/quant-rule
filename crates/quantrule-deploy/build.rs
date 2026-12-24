//! Build the deterministic repository config bundle embedded in `qr-deploy`.
//!
//! The v3 `data` service receives the repository `config/` tree as one
//! read-only Swarm config file. The archive is built from the checked-in tree
//! with fixed metadata so rendering is byte-identical across machines.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let config = manifest.join("../../config");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", config.display());
    let mut files = Vec::new();
    collect(&config, &config, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut archive = Vec::new();
    for (name, path) in files {
        let bytes = fs::read(&path)
            .unwrap_or_else(|error| panic!("cannot read config file {}: {error}", path.display()));
        append_entry(&mut archive, &name, &bytes);
    }
    archive.extend_from_slice(&[0u8; 1024]);
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("config_bundle.tar");
    fs::write(&out, archive)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", out.display()));
}

fn collect(root: &Path, directory: &Path, files: &mut Vec<(String, PathBuf)>) {
    let entries = fs::read_dir(directory).unwrap_or_else(|error| {
        panic!(
            "cannot read config directory {}: {error}",
            directory.display()
        )
    });
    for entry in entries {
        let entry = entry.unwrap_or_else(|error| {
            panic!(
                "cannot read config entry in {}: {error}",
                directory.display()
            )
        });
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .unwrap_or_else(|error| panic!("cannot inspect {}: {error}", path.display()));
        if metadata.is_dir() {
            collect(root, &path, files);
        } else if metadata.file_type().is_symlink() {
            panic!("config bundle refuses symlink {}", path.display());
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("config path inside root")
                .to_string_lossy()
                .replace('\\', "/");
            files.push((relative, path));
        }
    }
}

fn append_entry(archive: &mut Vec<u8>, name: &str, bytes: &[u8]) {
    assert!(
        !name.is_empty() && name.len() <= 100 && !name.contains(".."),
        "config bundle entry name is unsafe or too long: {name}"
    );
    let mut header = [0u8; 512];
    write_bytes(&mut header[0..100], name.as_bytes());
    write_octal(&mut header[100..108], 0o644);
    write_octal(&mut header[108..116], 0);
    write_octal(&mut header[116..124], 0);
    write_octal(&mut header[124..136], bytes.len() as u64);
    write_octal(&mut header[136..148], 0);
    header[148..156].fill(b' ');
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let sum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
    let checksum = format!("{sum:06o}\0 ");
    header[148..156].copy_from_slice(checksum.as_bytes());
    archive.extend_from_slice(&header);
    archive.extend_from_slice(bytes);
    let padding = (512 - (bytes.len() % 512)) % 512;
    archive.extend(std::iter::repeat_n(0u8, padding));
}

fn write_bytes(field: &mut [u8], bytes: &[u8]) {
    field[..bytes.len()].copy_from_slice(bytes);
}

fn write_octal(field: &mut [u8], value: u64) {
    let width = field.len() - 1;
    let digits = format!("{value:0width$o}", width = width);
    write_bytes(field, digits.as_bytes());
    field[width] = 0;
}
