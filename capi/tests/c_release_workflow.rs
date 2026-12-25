//! Checks `.github/workflows/c-release.yml` and the `Prebuilt archives` section of `docs/c-api.md`.
//! The tests read the files as text and use no network.
use std::fs;

fn root(path: &str) -> Result<String, String> {
    let full = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path);
    fs::read_to_string(&full).map_err(|e| format!("{full}: {e}"))
}

/// Returns the part of the workflow text that is the `release` job.
fn release_job(text: &str) -> Result<&str, String> {
    let start = text.find("\n  release:\n").ok_or("no release job")?;
    Ok(&text[start..])
}

fn check_workflow(text: &str) -> Result<(), String> {
    for want in [
        "'v*'",
        "'c-v*'",
        "workflow_dispatch:",
        "permissions:\n  contents: read",
        "SHA256SUMS.txt",
    ] {
        if !text.contains(want) {
            return Err(format!("missing {want}"));
        }
    }
    for line in text
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).ok_or("no uses")?.trim();
        let (_, rest) = spec.split_once('@').ok_or(format!("no pin: {line}"))?;
        let sha = rest.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("not a 40-hex pin: {line}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(&format!("target: {target}")) {
            return Err(format!("missing target {target}"));
        }
    }
    let job = release_job(text)?;
    let cond = job
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'")
        || !cond.contains("refs/tags/v")
        || !cond.contains("refs/tags/c-v")
    {
        return Err("release job is not gated on a tag push".into());
    }
    if cond.contains("workflow_dispatch") || !job.contains("needs: build") {
        return Err("release job can run on workflow_dispatch".into());
    }
    Ok(())
}

#[test]
fn workflow_passes_on_head() -> Result<(), String> {
    check_workflow(&root(".github/workflows/c-release.yml")?)
}

#[test]
fn workflow_fails_if_dispatch_can_release() -> Result<(), String> {
    let text = root(".github/workflows/c-release.yml")?.replace(
        "github.event_name == 'push' && ",
        "github.event_name == 'workflow_dispatch' || ",
    );
    assert!(check_workflow(&text).is_err());
    Ok(())
}

#[test]
fn workflow_fails_if_pin_removed() -> Result<(), String> {
    let text = root(".github/workflows/c-release.yml")?.replacen(
        "@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "@v7",
        1,
    );
    assert!(check_workflow(&text).is_err());
    Ok(())
}

/// Returns the text of the `build` matrix entries, one string per `- target:` entry.
fn matrix_entries(text: &str) -> Vec<&str> {
    let start = text.find("        include:\n").unwrap_or(0);
    let end = text
        .find("    runs-on: ${{ matrix.os }}")
        .unwrap_or(text.len());
    text[start..end]
        .split("          - target: ")
        .skip(1)
        .collect()
}

#[test]
fn matrix_has_ten_entries() {
    let text = root(".github/workflows/c-release.yml").unwrap_or_default();
    let entries = matrix_entries(&text);
    assert_eq!(entries.len(), 10);
    let baseline = entries
        .iter()
        .filter(|e| e.contains("level: baseline"))
        .count();
    assert_eq!(baseline, 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let found = entries
                .iter()
                .any(|e| e.starts_with(target) && e.contains(&format!("level: {level}")));
            assert!(found, "{target} {level}");
        }
    }
    let arm = entries
        .iter()
        .find(|e| e.starts_with("aarch64-pc-windows-msvc"));
    assert!(arm.is_some_and(|e| e.contains("os: windows-11-arm") && e.contains("static: lib")));
}

#[test]
fn level_builds_disable_fma_and_replay() {
    let text = root(".github/workflows/c-release.yml").unwrap_or_default();
    assert!(text.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("tests/c-archives/cpu.rs"));
    assert!(text.contains("RICEMATH_QMC_EXPECT_BACKEND=ctypes"));
    assert!(text.contains("python/tests/test_replay.py"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(text.contains("name: c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn release_counts_ten_archives() -> Result<(), String> {
    let text = root(".github/workflows/c-release.yml")?;
    let job = release_job(&text)?;
    assert!(job.contains("-eq 10"));
    assert!(!job.contains("-eq 5"));
    Ok(())
}

#[test]
fn docs_have_archive_table_normal_first() -> Result<(), String> {
    let doc = root("docs/c-api.md")?;
    let table = doc.find("| Archive |").ok_or("no table")?;
    let first = doc[table..].find("| baseline |").ok_or("no baseline row")? + table;
    for level in ["`x86-64-v3`", "`x86-64-v4`"] {
        let at = doc[table..].find(level).ok_or("no level row")? + table;
        assert!(first < at);
    }
    for want in [
        "aarch64-pc-windows-msvc",
        "/lib64/ld-linux-x86-64.so.2 --help",
    ] {
        assert!(doc.contains(want), "missing {want}");
    }
    Ok(())
}

#[test]
fn docs_have_prebuilt_archives() -> Result<(), String> {
    let doc = root("docs/c-api.md")?;
    for want in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-qmc/releases",
        "ricemath-qmc-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        if !doc.contains(want) {
            return Err(format!("missing {want}"));
        }
    }
    Ok(())
}
