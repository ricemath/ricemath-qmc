# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page python/README.md and its entry in python/pyproject.toml."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parents[1]
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")


def test_readme_example_prints_the_readme_output() -> None:
    """The first python block prints the text of the block after it."""
    found = re.search(
        r"^```python\n(.*?)^```\n.*?^```text\n(.*?)^```$", README, re.MULTILINE | re.DOTALL
    )
    assert found is not None
    code, expected = found.groups()
    paths = [str(PYTHON_DIR), os.environ.get("PYTHONPATH", "")]
    env = dict(os.environ, PYTHONPATH=os.pathsep.join(path for path in paths if path))
    done = subprocess.run(  # noqa: S603 -- the code is the example of this repository
        [sys.executable, "-B", "-c", code],
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    assert done.returncode == 0, done.stderr
    assert done.stdout == expected


def test_readme_sections_are_in_order() -> None:
    """The title is the first line and the sections have the given order."""
    assert README.splitlines()[0] == "# pyrmathqmc"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathqmc" in README


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """The package page is README.md and the project urls are present."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_readme_links_are_absolute() -> None:
    """PyPI does not resolve relative links."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    targets += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    targets += re.findall(r"(?:href|src)=\"([^\"]*)\"", README)
    targets += re.findall(r"<([a-z]+://[^>]*)>", README)
    assert targets
    assert [target for target in targets if not target.startswith("https://")] == []


def test_readme_has_no_repository_work_text() -> None:
    """The page is for users of the package."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        # Case matters: the class name UnknownError holds the letters of the third word.
        assert word not in README
