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
