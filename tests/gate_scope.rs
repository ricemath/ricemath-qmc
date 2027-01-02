//! The review gate scope: `tools/gate_scope.py --self-test` checks the language rules.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(output) = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .output()
    else {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        println!("skipped: python3 is not installed");
        return;
    };
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
#[cfg(unix)]
fn given_missing_tools_when_preflight_runs_then_all_are_named() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !script.is_file() {
        assert_ne!(std::env::var("RICEMATH_REPO_TESTS").as_deref(), Ok("1"));
        return;
    }
    let text = std::fs::read_to_string(script).expect("read the gate");
    let start = text.find("require_tools() {").expect("preflight function");
    let end = start + text[start..].find("\n}\n").expect("function end") + 3;
    let output = Command::new("/bin/bash")
        .args([
            "-c",
            &format!(
                "set -euo pipefail\n{}\nrequire_tools cargo python3 node",
                &text[start..end]
            ),
        ])
        .env("PATH", "")
        .output()
        .expect("run only the preflight function");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "MISSING TOOL: cargo\nMISSING TOOL: python3\nMISSING TOOL: node\n"
    );
    assert_eq!(output.stdout, Vec::<u8>::new());
}
