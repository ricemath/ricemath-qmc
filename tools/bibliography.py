#!/usr/bin/env python3
"""Check and write the bibliography: works, functions, methods and the gap list.

Standard library only. Run with `python3 -I tools/bibliography.py --check` or `--write`.
`--root DIR` selects another tree (the tests use a small sample).
"""

import re
import sys
import tomllib
from pathlib import Path

READS = ("none", "via", "direct")
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")


def slug(heading):
    """The anchor that a Markdown viewer gives to a heading."""
    text = re.sub(r"[^\w\s-]", "", heading.strip().lower())
    return re.sub(r"\s", "-", text)


def scan(root):
    """Return {public function name: (path, line index)} for the files of src/."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        if "/generated/" in rel:
            continue
        owner = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("}"):
                owner = None
            match = IMPL_RE.match(line)
            if match and " for " not in line:
                owner = match.group(1)
            fn = FN_RE.match(line)
            if fn:
                if fn.group(1) and owner is None:
                    continue
                found[f"{owner}::{fn.group(2)}" if fn.group(1) else fn.group(2)] = (rel, i)
    return found


def lines_of(path):
    """Read the non-comment lines of a list file."""
    if not path.is_file():
        return []
    return [
        x
        for x in path.read_text(encoding="utf-8").splitlines()
        if x.strip() and not x.startswith("#")
    ]


def load(root):
    """Load the register files."""
    bib = root / "docs" / "bibliography"
    works = (
        tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
        if (bib / "works.toml").is_file()
        else {}
    )
    funcs = (
        tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
        if (bib / "functions.toml").is_file()
        else {}
    )
    gaps = {}
    for line in lines_of(root / "docs" / "missing-citations.txt"):
        name, _, reason = line.partition("\t")
        gaps[name] = reason
    first = set(lines_of(bib / "first-gaps.txt"))
    return works, funcs, gaps, first


def headings(root, method):
    """True when the method reference points at an existing heading."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not file.startswith("docs/methods/") or not path.is_file():
        return False
    found = [
        slug(m.group(1))
        for m in re.finditer(r"^#+\s+(.*)$", path.read_text(encoding="utf-8"), re.MULTILINE)
    ]
    return anchor in found


def is_complete(root, name, funcs, seen=()):
    """Apply the rule for a complete function."""
    entry = funcs.get(name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(root, entry.get("of", ""), funcs, (*seen, name))
    if not headings(root, entry.get("method", "")):
        return False
    if kind in ("definition", "derived"):
        return True
    return any(
        r.get("role") != "see-also"
        and r.get("read") in ("direct", "via")
        and r.get("locator", "missing") != "missing"
        for r in entry.get("refs", [])
    )


def check_spec_works(root, works, funcs, errors) -> None:
    """A spec citation with a work key may not say more than the register."""
    level = dict.fromkeys(works, 0)
    for entry in funcs.values():
        for r in entry.get("refs", []):
            if r.get("work") in level and r.get("read") in READS:
                level[r["work"]] = max(level[r["work"]], READS.index(r["read"]))
    for path in sorted((root / "spec").glob("*.yaml")):
        cur = None
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"\s+work:\s*(\S+)", line)
            if m:
                cur = m.group(1)
                if cur not in works:
                    errors.append(
                        f"{path.name}: citation names work {cur}, which is not in works.toml; add it or remove work:"
                    )
                    cur = None
                continue
            m = re.match(r"\s+read:\s*(\S+)", line)
            if m and cur is not None:
                if m.group(1) in READS and READS.index(m.group(1)) > level[cur]:
                    errors.append(
                        f"{path.name}: citation of {cur} says read: {m.group(1)}, the register says less"
                    )
            if re.match(r"\s+- source:", line):
                cur = None


def check(root):
    """Return the list of errors."""
    works, funcs, gaps, first = load(root)
    public = scan(root)
    errors = []

    def covered(name):
        return name in funcs or (("::" in name) and name.split("::")[0] + "::*" in funcs)

    for name in public:
        if not covered(name) and name not in gaps:
            errors.append(
                f'{name}: no entry; write ["{name}"] in docs/bibliography/functions.toml or a line in docs/missing-citations.txt'
            )
    for name, entry in funcs.items():
        if name not in public and not name.endswith("::*"):
            errors.append(f"{name}: not a public function in src/; fix the name in functions.toml")
        if entry.get("kind") not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if entry.get("kind") == "same-as":
            if entry.get("of") not in public:
                errors.append(f"{name}: same-as needs `of` = a public function")
            continue
        if not headings(root, entry.get("method", "")):
            errors.append(
                f"{name}: method heading is missing; write the section and set method = docs/methods/<module>.md#<heading>"
            )
        for r in entry.get("refs", []):
            if r.get("work") not in works:
                errors.append(f"{name}: ref names no work: {r.get('work')}; add it to works.toml")
            if r.get("read") not in READS:
                errors.append(f"{name}: ref read must be direct, via or none")
            if r.get("role") not in ROLES:
                errors.append(f"{name}: ref role must be one of {sorted(ROLES)}")
            if r.get("read") == "via" and r.get("via") not in works:
                errors.append(f"{name}: read via needs `via` = the key of the work that was read")
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in (
                "",
                "missing",
            ):
                errors.append(
                    f"{name}: a direct or via ref needs a locator; write the page or equation that was read"
                )
    for name in public:
        if covered(name) and name in funcs and name in gaps and is_complete(root, name, funcs):
            errors.append(f"{name}: is complete; remove its line from docs/missing-citations.txt")
        if name in funcs and name not in gaps and not is_complete(root, name, funcs):
            errors.append(
                f"{name}: is not complete; add it to docs/missing-citations.txt with a reason"
            )
    for name in gaps:
        if name not in public:
            errors.append(f"{name}: gap name is not a public function in src/")
        if name not in first:
            errors.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt; the list only gets shorter"
            )
    check_spec_works(root, works, funcs, errors)
    for rel, text in render(root, works, funcs, gaps, public).items():
        path = root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{rel}: differs from the generated text; run python3 -I tools/bibliography.py --write"
            )
    return errors


def cite(work):
    """One plain citation line for a work."""
    parts = [
        "; ".join(work.get("authors", [])),
        f"({work.get('year', '')})",
        work.get("title", "") + ",",
    ]
    where = work.get("container") or work.get("publisher", "")
    if where:
        vol = work.get("volume", "")
        if vol:
            vol += f"({work['issue']})" if work.get("issue") else ""
        parts.append(
            " ".join(x for x in (where, vol) if x)
            + (f", {work['pages']}" if work.get("pages") else "")
        )
    return " ".join(parts).rstrip(",") + (f", doi `{work['doi']}`" if work.get("doi") else "") + "."


def read_words(work_key, funcs) -> str:
    """The read state of a work in plain words."""
    reads = {
        r.get("read")
        for e in funcs.values()
        for r in e.get("refs", [])
        if r.get("work") == work_key
    }
    if "direct" in reads:
        return "Read directly by the author of an entry."
    if "via" in reads:
        return "Taken from another work that was read."
    return "Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published."


def bib_text(works):
    """The BibTeX file."""
    out = []
    for key in sorted(works):
        w = works[key]
        kind = {"paper": "article", "book": "book"}.get(w.get("kind"), "misc")
        out.append(f"@{kind}{{{key},")
        out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
        out.append("  title = {" + w.get("title", "") + "},")
        out.append(f"  year = {{{w.get('year', '')}}},")
        for field, name in (
            ("container", "journal" if kind == "article" else "series"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if w.get(field):
                out.append(f"  {name} = {{{w[field]}}},")
        out.append("}\n")
    return "\n".join(out)


def page_text(works, funcs, gaps):
    """The bibliography page."""
    out = [
        "# Sources and methods\n",
        "Each public function names where its method comes from. A gap stays visible until it is closed.\n",
    ]
    out.append("## Works\n")
    for key in sorted(works):
        uses = sorted(
            n for n, e in funcs.items() if any(r.get("work") == key for r in e.get("refs", []))
        )
        out.append(f"### {key}\n\n{cite(works[key])}\n")
        out.append(
            f"Publication data checked: {works[key].get('checked', 'no')}. {read_words(key, funcs)}\n"
        )
        if uses:
            out.append("Functions: " + ", ".join(f"`{n}`" for n in uses) + ".\n")
    out.append("## Gaps\n")
    out.append("A function in this list has no complete source or derivation yet.\n")
    out.extend(f"- `{n}`: {gaps[n]}" for n in sorted(gaps))
    return "\n".join(out) + "\n"


def refs_text(name, entry, gaps):
    """The lines of the `# References` part of a rustdoc comment."""
    lines = ["", "# References", ""]
    if entry.get("kind") == "same-as":
        lines.append(f"- Same method as `{entry['of']}`.")
    else:
        lines.append(f"- Method: `{entry['method']}`.")
    for r in entry.get("refs", []):
        loc = r.get("locator", "missing")
        via = f", via `{r['via']}`" if r.get("via") else ""
        lines.append(f"- `{r['work']}` ({r['role']}), locator {loc}, read: {r['read']}{via}.")
    if name in gaps:
        lines.append(f"- Gap: {gaps[name]}.")
    return lines


def render(root, works, funcs, gaps, public):
    """Return {relative path: text} of every generated file."""
    out = {
        "docs/bibliography/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(works, funcs, gaps),
    }
    by_file = {}
    for name, (rel, idx) in public.items():
        if name in funcs:
            by_file.setdefault(rel, []).append((idx, name))
    for rel, items in by_file.items():
        text = (root / rel).read_text(encoding="utf-8")
        src = text.splitlines()
        for idx, name in sorted(items, reverse=True):
            top = idx
            while top > 0 and src[top - 1].strip().startswith("#["):
                top -= 1
            start = top
            while start > 0 and src[start - 1].startswith("///"):
                start -= 1
            indent = re.match(r"\s*", src[idx]).group(0)
            doc = list(src[start:top])
            cut = next((i for i, x in enumerate(doc) if x.strip() == "/// # References"), None)
            if cut is not None:
                doc = doc[: cut - 1] if cut > 0 and doc[cut - 1].strip() == "///" else doc[:cut]
            doc += [
                f"{indent}///{(' ' + x) if x else ''}" for x in refs_text(name, funcs[name], gaps)
            ]
            src[start:top] = doc
        out[rel] = "\n".join(src) + "\n"
    page = root / "docs" / "pages" / "functions.md"
    if page.is_file():
        out["docs/pages/functions.md"] = page_sources(page.read_text(encoding="utf-8"), funcs, gaps)
    readme = root / "README.md"
    if readme.is_file():
        done = sum(1 for n in public if n in funcs and is_complete(root, n, funcs))
        line = (
            f"**Sources and methods:** {done} of {len(public)} public functions have a complete source or derivation, "
            f"{len(gaps)} are listed as gaps; see [the bibliography](docs/pages/bibliography.md)."
        )
        text = readme.read_text(encoding="utf-8")
        if re.search(r"^\*\*Sources and methods:\*\*.*$", text, re.MULTILINE):
            text = re.sub(r"^\*\*Sources and methods:\*\*.*$", lambda _: line, text, flags=re.MULTILINE)
        else:
            text = text.rstrip("\n") + "\n\n" + line + "\n"
        out["README.md"] = text
    return out


def page_sources(text, funcs, gaps):
    """Put a Sources line into each function section of the functions page."""
    parts = re.split(r"(?m)^(?=### )", text)
    for i, part in enumerate(parts):
        m = re.match(r"### (\S+)", part)
        if not m or m.group(1) not in funcs:
            continue
        name, entry = m.group(1), funcs[m.group(1)]
        part = re.sub(r"(?m)^\*\*Sources:\*\*.*\n\n?", "", part)
        if entry.get("kind") == "same-as":
            line = f"**Sources:** same method as `{entry['of']}`."
        else:
            works = ", ".join(sorted({r["work"] for r in entry.get("refs", [])})) or "none"
            file, _, anchor = entry["method"].partition("#")
            line = f"**Sources:** method in [{file}](../methods/{file.split('/')[-1]}#{anchor}); works named: {works}."
        if name in gaps:
            line += f" Gap: {gaps[name]}."
        part = part.rstrip("\n")
        if re.search(r"(?m)^\*\*Method:\*\*", part):
            part = re.sub(
                r"(?m)^(\*\*Method:\*\*.*)$", lambda mm: mm.group(1) + "\n\n" + line, part, count=1
            )
        else:
            part += "\n\n" + line
        parts[i] = part + "\n\n"
    return "".join(parts).rstrip("\n") + "\n"


def main(argv) -> int:
    """Entry point."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        works, funcs, gaps, _ = load(root)
        for rel, text in render(root, works, funcs, gaps, scan(root)).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
        return 0
    if "--check" in argv:
        errors = check(root)
        for error in errors:
            print(f"bibliography: {error}")
        return 1 if errors else 0
    print("usage: bibliography.py --check | --write [--root DIR]")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
