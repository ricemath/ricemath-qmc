"""Write the function table and sections of vb/README.md from docs/pages/functions.md. Run: python3 -I tools/gen_vb_readme.py"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_pages as cp  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
BODY = ROOT / "tools/vb_page_body.md"


def pascal(name: str) -> str:
    return "SobolTableInit" if name == "SobolTable::new" else "".join(p.capitalize() for p in name.split("_"))


def main() -> None:
    lib = (ROOT / "src/lib.rs").read_text()
    funcs = [n for m in re.finditer(r"pub use [\w:]+::(\{[^}]*\}|\w+);", lib)
             for n in re.findall(r"\w+", m.group(1)) if re.fullmatch(r"[a-z][a-z0-9_]*", n)]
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
    out = out.replace("@@TABLE@@", "\n".join(rows)).replace("@@SECTIONS@@", "\n".join(secs)).replace("@@MISSING@@", miss)
    out = out.replace("@@CODE@@", (ROOT / "vb/example/Program.vb").read_text())
    (ROOT / "vb/README.md").write_text(out)


main()
