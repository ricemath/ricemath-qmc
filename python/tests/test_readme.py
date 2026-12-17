# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page python/README.md and its entry in python/pyproject.toml."""

import asyncio
import io
import locale
import re
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parents[1]
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")


def _blocks() -> list[tuple[str, str | None]]:
    """Return each python block with the text block that follows it, or None."""
    found = []
    pattern = re.compile(
        r"^( *)```python\n(.*?)^\1```\n(?:(?: *[^\n`]*\n)?\1```text\n(.*?)^\1```)?",
        re.MULTILINE | re.DOTALL,
    )
    for match in pattern.finditer(README):
        code = textwrap.dedent(match.group(2))
        expected = match.group(3)
        found.append((code, None if expected is None else textwrap.dedent(expected)))
    return found


def _decode_output(data: bytes) -> str:
    """Decode child output with the encoding and newlines of text mode."""
    encoding = "utf-8" if sys.flags.utf8_mode else locale.getencoding()
    with io.BytesIO(data) as raw, io.TextIOWrapper(raw, encoding=encoding) as text:
        return text.read()


async def _capture(argv: list[str]) -> subprocess.CompletedProcess[str]:
    """Run argv without a shell and capture text stdout and stderr."""
    process = await asyncio.create_subprocess_exec(
        *argv,
        cwd=PYTHON_DIR,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=30)
    except TimeoutError:
        process.kill()
        stdout, stderr = await process.communicate()
        raise subprocess.TimeoutExpired(
            argv,
            30,
            output=_decode_output(stdout),
            stderr=_decode_output(stderr),
        ) from None
    code = process.returncode
    if code is None:
        message = "child exited without a status"
        raise RuntimeError(message)
    return subprocess.CompletedProcess(argv, code, _decode_output(stdout), _decode_output(stderr))


def _run(code: str) -> subprocess.CompletedProcess[str]:
    """Run one readme snippet with this interpreter."""
    return asyncio.run(_capture([sys.executable, "-B", "-c", code]))


def test_readme_examples_print_the_readme_output() -> None:
    """Run each readme example and compare its printed text."""
    blocks = _blocks()
    assert len(blocks) > 40
    compared = 0
    for code, expected in blocks:
        done = _run(code)
        assert done.returncode == 0, (code, done.stderr)
        if expected is not None:
            assert done.stdout == expected, code
            compared += 1
    assert compared > 40


def test_readme_sections_are_in_order() -> None:
    """Check that the readme sections stay in order."""
    assert README.splitlines()[0] == "# pyrmathqmc"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathqmc" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_every_public_function_has_a_full_section() -> None:
    """Check that every public function has a full section."""
    stub = (PYTHON_DIR / "pyrmathqmc" / "_native_pyo3.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    assert len(names) >= 44
    parts = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.MULTILINE | re.DOTALL)
        assert match is not None, name
        for part in parts:
            assert f"**{part}:**" in match.group(1), (name, part)
        assert f"`{name}(" in match.group(1), name


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """Check that the project table names the readme and the urls."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_readme_links_are_absolute() -> None:
    """Check that every readme link is absolute or an anchor."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    targets += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    targets += re.findall(r"(?:href|src)=\"([^\"]*)\"", README)
    targets += re.findall(r"<([a-z]+://[^>]*)>", README)
    assert targets
    assert all(t.startswith(("https://", "#")) for t in targets)


def test_readme_has_the_languages_line_and_the_footer() -> None:
    """Check the languages line, the footer, and the release notes."""
    rust = "https://github.com/ricemath/ricemath-qmc/blob/main/README.md"
    assert f"**Languages:** [Rust]({rust})" in README
    assert "**[justanyone.com](https://justanyone.com)**" in README
    assert "Copyright (c) 2026 Kevin J. Rice" in README
    assert "## Release notes" in README


def test_readme_has_no_repository_work_text() -> None:
    """Check that the readme has no repository work text."""
    # Case matters: the class name UnknownError holds the letters of "owner".
    assert re.search(r"factory-progress|dev-0|owner|path/to/", README) is None
