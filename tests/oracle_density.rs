//! Density sampling contracts, checked without scientific Python dependencies.
use std::process::Command;

#[test]
fn density_preserves_inputs_fills_gaps_and_saturates() {
    let script = r#"
import ast
from pathlib import Path
source = ast.parse(Path("tools/oracle/gen_fixtures.py").read_text())
helpers = [n for n in source.body if isinstance(n, ast.FunctionDef)
           and n.name in {"density_grid", "output_directory"}]
namespace = {"U64": (1 << 64) - 1}
exec("import heapq; from itertools import pairwise; from pathlib import Path; import os", namespace)
exec(compile(ast.Module(body=helpers, type_ignores=[]), "helpers", "exec"), namespace)
from functools import partial
grid = partial(namespace["density_grid"], density=10)
original = [0, 1, 7, 100, (1 << 64) - 1]
dense = grid(original)
assert len(dense) == 50 and len(set(dense)) == 50
assert set(original) <= set(dense)
assert min(dense) == 0 and max(dense) == (1 << 64) - 1
assert grid([0, 1], maximum=1) == [0, 1]
assert len(grid([3], maximum=20)) == 10
for density in [2, 3, 10, 100]:
    sample = namespace["density_grid"]([1, 3], maximum=7, density=density)
    assert len(sample) == min(2 * density, 8)
    assert {1, 3} <= set(sample) <= set(range(8))
assert namespace["density_grid"]([0], maximum=0, density=10) == [0]
grid = partial(namespace["density_grid"], density=1)
assert grid(original) == original
out = namespace["output_directory"]
assert out(None, 1) == "tests/fixtures"
for path, density in [(None, 10), ("tests/fixtures", 10),
                      ("tests/fixtures/subdir", 10), ("tests", 10),
                      ("src/generated", 10), (".", 10), (None, 0)]:
    try:
        out(path, density)
    except ValueError:
        pass
    else:
        raise AssertionError((path, density))
assert out("target/dense-oracle", 10) == "target/dense-oracle"
"#;
    let output = match Command::new("python3").args(["-I", "-c", script]).output() {
        Ok(output) => output,
        Err(error) => {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
