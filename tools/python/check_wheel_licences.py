"""Check that every .whl in FOLDER holds the licence files of the repository root.

Each wheel must hold <name>.dist-info/licenses/<name> for LICENSE-MIT, LICENSE-APACHE and NOTICE,
and its text must equal the root file. Line ends are made the same before the comparison,
because Windows can change them. The script stops (exit 1) on the first wheel that fails.
Standard library only.
"""

import pathlib
import re
import sys
import zipfile

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Return DATA with every line end written as a single LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def problems(wheel: pathlib.Path, root: pathlib.Path = REPO_ROOT) -> list[str]:
    """Return the reasons why WHEEL lacks a licence file; [] means it holds all of them."""
    found: list[str] = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in LICENCES:
            pattern = re.compile(r"^[^/]+\.dist-info/licenses/" + re.escape(name) + r"$")
            copies = [n for n in names if pattern.match(n)]
            if not copies:
                found.append(f"{wheel.name} lacks *.dist-info/licenses/{name}")
                continue
            expected = normal((root / name).read_bytes())
            found.extend(
                f"{wheel.name}: {copy} differs from the root {name}"
                for copy in copies
                if normal(archive.read(copy)) != expected
            )
    return found


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences.py: no .whl file in {folder}", file=sys.stderr)
        return 1
    for wheel in wheels:
        bad = problems(wheel)
        if bad:
            for line in bad:
                print(f"check_wheel_licences.py: {line}", file=sys.stderr)
            return 1
        print(f"licences ok: {wheel.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
