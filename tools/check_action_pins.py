"""Gate check of GitHub Action pins, standard library only: python3 -I tools/check_action_pins.py.

Scans .github/workflows/*.yml. Fails when a file pins pypa/gh-action-pypi-publish to the
known-bad commit, or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase
hex characters. The check makes no network call.
--self-test runs the check on three in-memory cases: the bad pin, a short sha and a correct file.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return one problem message per bad line of a workflow file."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1)
        if "@" not in target:
            continue
        repo, ref = target.rsplit("@", 1)
        if repo.startswith(("./", "docker://")):
            continue
        if repo == "pypa/gh-action-pypi-publish" and ref == BAD_PYPI_PIN:
            problems.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish pinned to "
                f"{BAD_PYPI_PIN}, which does not exist; "
                "use 7245906fb61fa33a13554f9d5fb856fe61758086 (v1.14.3)"
            )
        elif not SHA.match(ref):
            problems.append(f"{name}:{number}: {repo}@{ref} is not a 40 lowercase hex commit sha")
    return problems


def self_test() -> int:
    """Run the three self-test cases; return 0 when every case gives the expected result."""
    good = "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n"
    bad_pin = ("      - uses: pypa/gh-action-pypi-publish@" + BAD_PYPI_PIN + " # v1.14.3\n")
    short = "      - uses: actions/checkout@11bd719 # v4.2.2\n"
    cases = [
        ("bad pin", bad_pin, 1),
        ("short sha", short, 1),
        ("correct file", good, 0),
    ]
    failures = 0
    for label, text, expected in cases:
        found = check_text("case.yml", text)
        if len(found) != expected:
            print("self-test FAILED: " + label + ": expected " + str(expected)
                  + " problem(s), got " + str(len(found)))
            failures += 1
    if failures:
        return 1
    print("self-test OK: 3 cases")
    return 0


def main() -> int:
    """Check every workflow file of the repository."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    problems = []
    for path in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
        rel = path.relative_to(ROOT).as_posix()
        problems += check_text(rel, path.read_text(encoding="utf-8"))
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("action pins: all workflow pins are 40-hex commit shas")
    return 0


if __name__ == "__main__":
    sys.exit(main())
