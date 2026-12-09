# Copyright (c) 2026 Kevin J. Rice
"""The checked example and the lines this row adds to the documents."""

import ast
import os
import subprocess
import sys
from pathlib import Path

import pyrmathqmc as q

ROOT = Path(__file__).resolve().parents[2]
EXAMPLE = ROOT / "python" / "examples" / "example.py"
PYTHON_DOC = ROOT / "docs" / "python.md"
_SECTIONS = (
    "## Status",
    "## Why ctypes",
    "## Setup",
    "## API",
    "## Threads",
    "## Equal bits",
    "## Example",
)


def text_block(path: Path, marker: str) -> str:
    """Return the non-empty text block after `marker`, with its final newline."""
    parts = path.read_text(encoding="utf-8").split(marker, 1)
    assert len(parts) == 2, marker
    body = parts[1].split("```text\n", 1)
    assert len(body) == 2, marker
    block, fence, _rest = body[1].partition("\n```")
    assert fence, marker
    assert block.strip(), marker
    return block + "\n"


def test_example_output_matches_python_and_c_blocks() -> None:
    """Given the example, when it runs, then its output equals both documented blocks."""
    env = os.environ.copy()
    env["PYTHONPATH"] = str(ROOT / "python")
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        check=False,
        capture_output=True,
        text=True,
        env=env,
        cwd=ROOT,
    )
    assert run.returncode == 0, run.stderr
    documented = text_block(
        PYTHON_DOC,
        "<!-- expected output of python/examples/example.py -->",
    )
    c_block = text_block(
        ROOT / "docs" / "c-api.md",
        "<!-- expected output of capi/examples/example.c -->",
    )
    assert run.stdout == documented
    assert documented == c_block


def test_python_doc_has_sections_and_names_every_export() -> None:
    """Given the document, when read, then it has the required sections and export names."""
    doc = PYTHON_DOC.read_text(encoding="utf-8")
    lines = set(doc.splitlines())
    for heading in _SECTIONS:
        assert heading in lines, heading
    assert doc.index("## Status") < doc.index("## Why ctypes") < doc.index("## Setup")
    assert doc.index("## Setup") < doc.index("## API") < doc.index("## Threads")
    assert doc.index("## Threads") < doc.index("## Equal bits") < doc.index("## Example")
    assert "not published" not in doc
    assert "## Install" in lines
    assert "pip install pyrmathqmc" in doc
    assert "import pyrmathqmc" in doc
    assert "PYTHONPATH=python" in doc
    assert "RICEMATH_QMC_LIB" in doc
    assert "cargo build" in doc
    api = doc.split("## API", 1)[1].split("\n## ", 1)[0]
    for name in vars(q)["__all__"]:
        assert f"`{name}`" in api, name


def test_example_imports_only_the_package_and_sys() -> None:
    """The example imports only the package and sys, and writes with sys.stdout.write."""
    source = EXAMPLE.read_text(encoding="utf-8")
    tree = ast.parse(source)
    modules: set[str] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            modules.update(alias.name.split(".", 1)[0] for alias in node.names)
        elif isinstance(node, ast.ImportFrom) and node.module is not None:
            modules.add(node.module.split(".", 1)[0])
    assert modules == {"sys", "pyrmathqmc"}
    assert "sys.stdout.write" in source


def test_readme_changelog_and_plan_name_python() -> None:
    """README, CHANGELOG and PLAN gain the Python lines in the required places."""
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    languages = readme.split("\n## Other languages\n", 1)[1].split("\n## ", 1)[0]
    section = languages.split("\n### Python\n", 1)[1].split("\n### ", 1)[0]
    assert "ctypes" in section
    assert "not yet published" in section
    assert "[docs/python.md](docs/python.md)" in section
    unreleased = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8").split("## 0.1.0", 1)[0]
    assert "[docs/python.md](docs/python.md)" in unreleased
    rows = (ROOT / "PLAN.md").read_text(encoding="utf-8").split("## Rows", 1)[1]
    assert "PYTHON-1 to -4" in rows.split("## ", 1)[0]
