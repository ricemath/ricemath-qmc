//! Assistant catalogue contract checks that do not need a compiled Python binding.

use std::process::Command;

fn python(code: &str) {
    // The unpacked crates.io package has no tools/ or docs/ folder: nothing to check there.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_assistant.py").is_file() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run assistant contract check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_public_function_is_named() {
    python(
        r#"
import runpy
from types import ModuleType
c = runpy.run_path("tools/check_assistant.py")
package = ModuleType("example")
exec("def new_public(): return 1", vars(package))
functions = c["public"](package)
errors = c["check"]({"groups": [], "functions": []}, [], functions)
assert "new_public: no entry" in errors, errors
"#,
    );
}

#[test]
fn every_question_finds_its_function_in_first_three() {
    python(
        r#"
import json
import runpy
from pathlib import Path
c = runpy.run_path("tools/check_assistant.py")
data = json.loads(Path(c["DATA"]).read_text())
questions = Path(c["QUESTIONS"]).read_text().splitlines()
assert 20 <= len(questions) <= 50
assert {e["group"] for e in data["functions"]} == {g["id"] for g in data["groups"]}
for row in questions:
    question, name = row.split("\t")
    assert name not in question
    found = c["search"](data["functions"], question)[:3]
    assert name in found, (question, name, found)
"#,
    );
}

#[test]
fn wheel_data_is_declared_and_equals_documented_catalogue() {
    python(
        r#"
import json
import tomllib
from pathlib import Path
source = Path("docs/assistant/functions.json").read_bytes()
assert Path("python/pyrmathqmc/assistant.json").read_bytes() == source
assert json.loads(source)["library"] == "pyrmathqmc"
config = tomllib.loads(Path("python/pyproject.toml").read_text())
assert {"path": "pyrmathqmc/assistant.json", "format": "wheel"} in config["tool"]["maturin"]["include"]
"#,
    );
}
