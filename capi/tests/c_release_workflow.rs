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
