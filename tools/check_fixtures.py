"""Gate check of the fixtures, standard library only: python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file, of the generated tables
(src/generated/primes.rs, src/generated/sobol.rs) and of the generator sources
(tools/oracle/oracle.py, tools/oracle/gen_fixtures.py), and the number of data rows of each
fixture file. A hand edit of a fixture or of a generated table, or a change of a generator
source without a new run of the generator, changes a sha256 and fails this check. Every file
in tests/fixtures/ and in src/generated/ must be listed, and each fixture file must start
with the generator header line.
"""

import hashlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
GENERATED = ROOT / "src" / "generated"
NEEDED = ["src/generated/primes.rs", "src/generated/sobol.rs", "tools/oracle/oracle.py",
          "tools/oracle/gen_fixtures.py"]
HEADER = "# generator: tools/oracle/gen_fixtures.py "


def check_entry(line: str, listed: set[pathlib.Path]) -> list[str]:
    """Check one MANIFEST line and return its error messages."""
    digest, rows, rel = line.split(None, 2)
    path = ROOT / rel
    listed.add(path)
    if not path.is_file():
        return [f"{rel}: listed in MANIFEST but missing"]
    errors = []
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
    if path.parent == FIX:
        text = data.decode("utf-8").splitlines()
        if not text or not text[0].startswith(HEADER):
            errors.append(f"{rel}: first line is not the generator header")
        body = [t for t in text if not t.startswith("#")]
        if len(body) - 1 != int(rows):
            errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")
    return errors


def check_listing(listed: set[pathlib.Path]) -> list[str]:
    """Return the errors for files that are not listed or that are needed and not listed."""
    errors = [
        f"{path.relative_to(ROOT)}: not listed in tests/fixtures/MANIFEST"
        for path in sorted(FIX.iterdir()) + sorted(GENERATED.iterdir())
        if path.name != "MANIFEST" and path not in listed
    ]
    errors.extend(
        f"{rel}: must be listed in tests/fixtures/MANIFEST"
        for rel in NEEDED
        if ROOT / rel not in listed
    )
    return errors


def main() -> None:
    """Run the checks, print the errors and exit 1 when there is one."""
    errors: list[str] = []
    listed: set[pathlib.Path] = set()
    lines = (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith("#") or not line.strip():
            continue
        errors += check_entry(line, listed)
    errors += check_listing(listed)
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")


if __name__ == "__main__":
    main()
