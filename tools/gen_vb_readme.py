"""Write the tables and sections of vb/README.md.

Run: python3 -I tools/gen_vb_readme.py
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_pages as cp

ROOT = Path(__file__).resolve().parent.parent
BODY = ROOT / "tools/vb_page_body.md"


def pascal(name: str) -> str:
    """Return the C# method name for a Rust function name."""
    if name == "SobolTable::new":
        return "SobolTableInit"
    return "".join(p.capitalize() for p in name.split("_"))


def main() -> None:
    """Build vb/README.md from the page body and the function reference."""
    lib = (ROOT / "src/lib.rs").read_text()
    uses = re.finditer(r"pub use [\w:]+::(\{[^}]*\}|\w+);", lib)
    names = [n for m in uses for n in re.findall(r"\w+", m.group(1))]
    funcs = [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n)]
    # Generated forms inherit the plain function's page and language coverage.
    generated = {n for p in (ROOT / "src/generated").glob("*.rs")
                 for n in re.findall(r"^pub fn (\w+)", p.read_text(), flags=re.MULTILINE)}
    funcs = [n for n in funcs if n not in generated]
    funcs.append("SobolTable::new")
    _, ref = cp.check_reference((ROOT / "docs/pages/functions.md").read_text(), funcs)
    cs = (ROOT / "csharp/src/Qmc.cs").read_text()
    have = set(re.findall(r"public static \S+ (\w+)[<(]", cs))
    present = [f for f in funcs if pascal(f) in have]
    missing = [f for f in funcs if f not in present]
    rows = ["| Method | What it does |", "| --- | --- |"]
    secs = []
    for f in present:
        plain = ref[cp.key(f)]
        rows.append(f"| `{pascal(f)}` | {plain.split('. ')[0].rstrip('.')}. |")
        title = f if "::" in f else pascal(f)
        note = f"\nIn Visual Basic, the method is `{pascal(f)}`.\n" if "::" in f else ""
        secs.append(f"### {title}\n{note}\n**In plain words:** {plain}\n")
    miss = ", ".join(f"`{m}`" for m in missing)
    out = BODY.read_text()
    out = out.replace("@@TABLE@@", "\n".join(rows))
    out = out.replace("@@SECTIONS@@", "\n".join(secs)).replace("@@MISSING@@", miss)
    out = out.replace("@@CODE@@", (ROOT / "vb/example/Program.vb").read_text())
    (ROOT / "vb/README.md").write_text(out)


if __name__ == "__main__":
    main()
