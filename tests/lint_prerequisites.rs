//! Missing lint tools are reported before traversing the repository.

#[test]
fn given_no_ruff_when_lint_checked_then_no_repository_scan_runs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/lint/check_lints.py").exists() {
        return;
    }
    let script = r#"
import importlib.util
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('lint_check', 'tools/lint/check_lints.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
with patch.object(module.shutil, 'which', return_value=None):
    with patch.object(module, 'files', side_effect=AssertionError('repository scanned')):
        assert module.check(Path('.')) == ['check_lints: configuration: MISSING TOOL: ruff']
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .expect("python3 runs the lint prerequisite regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
