//! Linux only: the built shared library carries a SONAME, and a program linked with its
//! full path records only the short name. The test reads ELF metadata with `readelf -d`.
//! It needs a built `libricemath_qmc_capi.so` under the target folder (run `cargo build` first).
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const LIB_FILE: &str = "libricemath_qmc_capi.so";
const SHORT_NAME: &str = "libricemath_qmc_capi.so";

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root().join("target"))
}

/// Returns the built shared library, from the debug or the release folder.
fn built_library() -> Result<PathBuf, String> {
    ["debug", "release"]
        .iter()
        .map(|profile| target_dir().join(profile).join(LIB_FILE))
        .find(|path| path.is_file())
        .ok_or_else(|| format!("no {LIB_FILE} under the target folder; run cargo build first"))
}

fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{cmd:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Returns the SONAME (`Library soname: [...]`) of an ELF file, if it has one.
fn soname(path: &Path) -> Result<Option<String>, String> {
    let text = run(Command::new("readelf").arg("-d").arg(path))?;
    Ok(text.lines().find_map(|line| {
        let start = line.find("Library soname: [")? + "Library soname: [".len();
        let end = line[start..].find(']')? + start;
        Some(line[start..end].to_string())
    }))
}

/// Returns the NEEDED entries (`Shared library: [...]`) of an ELF file.
fn needed(path: &Path) -> Result<Vec<String>, String> {
    let text = run(Command::new("readelf").arg("-d").arg(path))?;
    Ok(text
        .lines()
        .filter_map(|line| {
            let start = line.find("Shared library: [")? + "Shared library: [".len();
            let end = line[start..].find(']')? + start;
            Some(line[start..end].to_string())
        })
        .collect())
}

#[test]
fn given_a_linux_build_when_read_then_the_soname_is_the_short_name() -> Result<(), String> {
    let lib = built_library()?;
    assert_eq!(soname(&lib)?.as_deref(), Some(SHORT_NAME));
    Ok(())
}

#[test]
fn given_a_program_linked_with_the_full_path_when_read_then_needed_has_only_the_short_name(
) -> Result<(), String> {
    let lib = built_library()?;
    let root = workspace_root();
    let out_dir = target_dir().join("soname-test");
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let exe = out_dir.join("link_by_full_path");
    run(Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe))?;
    let names = needed(&exe)?;
    assert!(
        names.iter().any(|n| n == SHORT_NAME),
        "NEEDED has no {SHORT_NAME}: {names:?}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED keeps a folder: {names:?}"
    );
    Ok(())
}
