//! Checks that `.github/workflows/release-ci.yml` tests the unpacked crate package in each job.
//! The tests read the workflow as text and use no network.
use std::fs;

fn workflow() -> String {
    let path = format!("{}/../.github/workflows/release-ci.yml", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Returns the text of the job `name` (up to the next job or the end of the file).
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).unwrap_or_else(|| panic!("no job {name}"));
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| {
            let tail = &rest[i + 3..];
            !tail.starts_with(' ') && !tail.starts_with('\n') && tail.contains(":\n") && {
                let line = tail.lines().next().unwrap_or("");
                line.ends_with(':') && !line.starts_with('#')
            }
        })
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn given_the_three_jobs_when_read_then_each_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(body.contains("cargo package --no-verify --allow-dirty --locked"), "{name}: no cargo package");
        assert!(body.contains("tar -xzf"), "{name}: no unpack");
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
        assert!(body.contains("\"$LIB_CRATE\"-*"), "{name}: the crate name is not LIB_CRATE");
    }
    assert!(job(&text, "native").contains("cargo test --release)"));
    assert!(job(&text, "musl").contains("cargo test --release)"));
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
}

#[test]
fn given_the_native_and_alpine_jobs_when_read_then_each_checks_for_exactly_one_crate_file() {
    let text = workflow();
    assert!(job(&text, "native").contains("\"${#crates[@]}\" -ne 1"));
    assert!(job(&text, "native").contains("expected exactly one .crate file"));
    assert!(job(&text, "musl").contains("\"$#\" -ne 1"));
    assert!(job(&text, "musl").contains("expected exactly one .crate file"));
}

#[test]
fn given_the_native_job_when_read_then_the_windows_path_goes_through_cygpath() {
    let text = workflow();
    assert!(job(&text, "native").contains("\"$RUNNER_OS\" = Windows"));
    assert!(job(&text, "native").contains("cygpath -u \"$pkg_dir\""));
}

#[test]
fn given_the_cross_config_when_read_then_the_two_qemu_targets_use_the_native_runner() {
    let path = format!("{}/../.github/cross.toml", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(text.contains(&format!("[target.{target}]")), "{target} missing");
    }
    assert_eq!(text.matches("runner = \"native\"").count(), 2);
}
