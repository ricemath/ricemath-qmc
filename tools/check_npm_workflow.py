"""Gate check of the npm publish workflow, standard library only.

Usage:
  python3 -I tools/check_npm_workflow.py [.github/workflows/npm.yml]
  python3 -I tools/check_npm_workflow.py --self-test

The check reads one workflow file and fails, with the file and line, when:
  - a step runs `npm publish` without `--dry-run` and can run on workflow_dispatch;
  - a publish job has no `environment: npm`;
  - the tag pattern is not `npm-v*`, or workflow_dispatch is missing;
  - the tag/version check (npm-v plus the version of wasm/js/package.json) is missing;
  - an action is not pinned by a 40-character commit sha with a version comment.
The self-test runs each failure on a changed copy of a good file, and the good file itself.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ".github/workflows/npm.yml"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"^[\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40} # v\S")
JOB = re.compile(r"^  ([A-Za-z][\w-]*):\s*$")
TAG_CONDITION = "github.ref_type == 'tag'"
TAG_PATTERN = "startsWith(github.ref_name, 'npm-v')"
VERSION_CHECK = 'require("./wasm/js/package.json").version'


def jobs_of(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to the (first, last) line numbers of its block, 1-based."""
    blocks: dict[str, tuple[int, int]] = {}
    start = None
    name = None
    for number, line in enumerate(lines, start=1):
        match = JOB.match(line)
        if match:
            if name is not None:
                blocks[name] = (start, number - 1)
            name, start = match.group(1), number
        elif name is not None and line and not line.startswith((" ", "#")):
            blocks[name] = (start, number - 1)
            name = None
    if name is not None:
        blocks[name] = (start, len(lines))
    return blocks


def trigger_faults(name: str, lines: list[str]) -> list[str]:
    """Tag pattern and workflow_dispatch trigger."""
    tags = [n for n, line in enumerate(lines, 1) if re.match(r"^\s*tags:", line)]
    problems = []
    if not any(re.match(r'^\s*tags:\s*\[\s*"npm-v\*"\s*\]\s*$', lines[n - 1]) for n in tags):
        problems.append(f'{name}:{tags[0] if tags else 1}: tag pattern must be "npm-v*"')
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        problems.append(f"{name}:1: workflow_dispatch trigger is missing")
    return problems


def job_faults(name: str, lines: list[str]) -> list[str]:
    """Each npm publish without --dry-run must sit in a tag-only job with environment npm."""
    problems = []
    for job, (first, last) in jobs_of(lines).items():
        body = lines[first - 1:last]
        condition = ""
        for line in body:
            match = re.match(r"^    if:\s*(.*)$", line)
            if match:
                condition = match.group(1)
        has_environment = any(re.match(r"^    environment:\s*npm\s*$", b) for b in body)
        for offset, line in enumerate(body, start=first):
            if "npm publish" not in line or "--dry-run" in line:
                continue
            if TAG_CONDITION not in condition:
                problems.append(f"{name}:{offset}: npm publish without --dry-run in job {job} "
                                "can run on workflow_dispatch; the job needs if: " + TAG_CONDITION)
            if TAG_PATTERN not in condition:
                problems.append(
                    f"{name}:{offset}: publish in job {job} is not limited to tags npm-v*")
            if not has_environment:
                problems.append(f"{name}:{offset}: publish in job {job} has no environment: npm")
    return problems


def check_text(name: str, text: str) -> list[str]:
    """Return one problem message per failed rule; each names the file and line."""
    lines = text.splitlines()
    problems = trigger_faults(name, lines) + job_faults(name, lines)
    if not any(VERSION_CHECK in line for line in lines) or not any(
        "npm-v$version" in line for line in lines
    ):
        problems.append(f"{name}:1: tag/version check is missing: the tag must equal npm-v "
                        "plus the version of wasm/js/package.json")
    for number, line in enumerate(lines, start=1):
        if USES.match(line) and not PINNED.match(line.split("uses:", 1)[1].strip()):
            problems.append(f"{name}:{number}: action is not pinned by a 40-character "
                            "commit sha with a version comment")
    return problems


GOOD = """# test copy
name: npm
on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag equals npm-v plus the version
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p 'require("./wasm/js/package.json").version')
          test "$GITHUB_REF_NAME" = "npm-v$version"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Run the good file and one changed file per failure; 0 when each case gives its expected result."""
    dry_run = "npm publish --dry-run --access public"
    cases = [
        ("good file", GOOD, None),
        ("publish without dry-run on dispatch",
         GOOD.replace(dry_run, "npm publish --access public"), "workflow_dispatch"),
        ("publish job without environment",
         GOOD.replace("    environment: npm\n", ""), "has no environment: npm"),
        ("tag pattern not npm-v*",
         GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'), "tag pattern"),
        ("tag/version check missing",
         GOOD.replace('test "$GITHUB_REF_NAME" = "npm-v$version"', "true"), "tag/version check"),
        ("action not pinned by sha",
         GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "@v4"), "not pinned"),
    ]
    failures = 0
    for label, text, expected in cases:
        found = check_text("case.yml", text)
        ok = not found if expected is None else any(expected in problem for problem in found)
        if not ok:
            print("self-test FAILED: " + label + ": " + repr(found))
            failures += 1
    if failures:
        return 1
    print("self-test OK: " + str(len(cases)) + " cases")
    return 0


def main() -> int:
    """Check the workflow file named on the command line, or the default one."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    path = pathlib.Path(arguments[0]) if arguments else ROOT / DEFAULT
    problems = check_text(path.as_posix(), path.read_text(encoding="utf-8"))
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("npm workflow: publish rules hold in " + path.as_posix())
    return 0


if __name__ == "__main__":
    sys.exit(main())
