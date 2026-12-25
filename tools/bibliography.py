"""Check and write the bibliography: works, functions, methods and the gap list.

Standard library only. Run with `python3 -I tools/bibliography.py --check` or `--write`.
`--root DIR` selects another tree (the tests use a small sample).
"""

import re
import sys
import tomllib
from pathlib import Path

Table = dict[str, dict]
READS = ("none", "via", "direct")
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
HOW = "run python3 -I tools/bibliography.py --write"


def slug(heading: str) -> str:
    """Return the anchor that a Markdown viewer gives to a heading."""
    text = re.sub(r"[^\w\s-]", "", heading.strip().lower())
    return re.sub(r"\s", "-", text)


def scan(root: Path) -> dict[str, tuple[str, int]]:
    """Return {public function name: (path, line index)} for the files of src/."""
    found: dict[str, tuple[str, int]] = {}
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
            if not fn:
                continue
            if not fn.group(1):
                found[fn.group(2)] = (rel, i)
            elif owner is not None:
                found[f"{owner}::{fn.group(2)}"] = (rel, i)
    return found


def lines_of(path: Path) -> list[str]:
    """Read the lines of a list file that are not empty and not comments."""
    if not path.is_file():
        return []
    text = path.read_text(encoding="utf-8").splitlines()
    return [x for x in text if x.strip() and not x.startswith("#")]


def read_toml(path: Path) -> Table:
    """Read a TOML file, or return an empty table when it is missing."""
    if not path.is_file():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def load(root: Path) -> tuple[Table, Table, dict[str, str], set[str]]:
    """Load the register files."""
    bib = root / "docs" / "bibliography"
    works = read_toml(bib / "works.toml")
    funcs = read_toml(bib / "functions.toml")
    gaps = {}
    for line in lines_of(root / "docs" / "missing-citations.txt"):
        name, _, reason = line.partition("\t")
        gaps[name] = reason
    return works, funcs, gaps, set(lines_of(bib / "first-gaps.txt"))


def has_heading(root: Path, method: str) -> bool:
    """Return True when the method reference points at an existing heading."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not file.startswith("docs/methods/") or not path.is_file():
        return False
    text = path.read_text(encoding="utf-8")
    return anchor in [slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*)$", text, re.MULTILINE)]


def is_read_ref(ref: dict) -> bool:
    """Return True when a ref counts as a source that was read."""
    return (
        ref.get("role") != "see-also"
        and ref.get("read") in ("direct", "via")
        and ref.get("locator", "missing") != "missing"
    )


def is_complete(root: Path, name: str, funcs: Table, seen: tuple = ()) -> bool:
    """Apply the rule for a complete function."""
    entry = funcs.get(name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(root, entry.get("of", ""), funcs, (*seen, name))
    if not has_heading(root, entry.get("method", "")):
        return False
    if kind in ("definition", "derived"):
        return True
    return any(is_read_ref(r) for r in entry.get("refs", []))


def read_levels(works: Table, funcs: Table) -> dict[str, int]:
    """Return the highest read level that the register gives each work."""
    level = dict.fromkeys(works, 0)
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            if ref.get("work") in level and ref.get("read") in READS:
                level[ref["work"]] = max(level[ref["work"]], READS.index(ref["read"]))
    return level


def check_spec_file(path: Path, works: Table, level: dict[str, int]) -> list[str]:
    """Check the work and read keys of the citations of one spec file."""
    errors = []
    current = None
    for line in path.read_text(encoding="utf-8").splitlines():
        work = re.match(r"\s+work:\s*(\S+)", line)
        read = re.match(r"\s+read:\s*(\S+)", line)
        if re.match(r"\s+- source:", line):
            current = None
        elif work:
            current = work.group(1)
            if current not in works:
                errors.append(f"{path.name}: citation names work {current}; add it to works.toml")
                current = None
        elif (
            read
            and current is not None
            and read.group(1) in READS
            and (READS.index(read.group(1)) > level[current])
        ):
            errors.append(
                f"{path.name}: citation of {current} says read: {read.group(1)},"
                " the register says less"
            )
    return errors


def check_refs(name: str, entry: dict, works: Table) -> list[str]:
    """Check the refs of one entry."""
    errors = []
    for ref in entry.get("refs", []):
        if ref.get("work") not in works:
            errors.append(f"{name}: ref names no work: {ref.get('work')}; add it to works.toml")
        if ref.get("read") not in READS:
            errors.append(f"{name}: ref read must be direct, via or none")
        if ref.get("role") not in ROLES:
            errors.append(f"{name}: ref role must be one of {sorted(ROLES)}")
        if ref.get("read") == "via" and ref.get("via") not in works:
            errors.append(f"{name}: read via needs `via` = the key of the work that was read")
        if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in (
            "",
            "missing",
        ):
            errors.append(f"{name}: a direct or via ref needs a locator; write what was read")
    return errors


def check_entry(root: Path, name: str, entry: dict, ctx: tuple) -> list[str]:
    """Check one entry of functions.toml. ctx is (public names, works)."""
    public, works = ctx
    errors = []
    if name not in public and not name.endswith("::*"):
        errors.append(f"{name}: not a public function in src/; fix the name in functions.toml")
    if entry.get("kind") not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if entry.get("kind") == "same-as":
        if entry.get("of") not in public:
            errors.append(f"{name}: same-as needs `of` = a public function")
        return errors
    if not has_heading(root, entry.get("method", "")):
        errors.append(
            f"{name}: method heading is missing; write the section and set"
            " method = docs/methods/<module>.md#<heading>"
        )
    return errors + check_refs(name, entry, works)


def check_lists(root: Path, public: dict, funcs: Table, lists: tuple) -> list[str]:
    """Check the entries against the gap list. lists is (gaps, first-gaps)."""
    gaps, first = lists
    errors = []
    for name in public:
        covered = name in funcs or f"{name.split('::')[0]}::*" in funcs
        if not covered and name not in gaps:
            errors.append(
                f'{name}: no entry; write ["{name}"] in docs/bibliography/functions.toml'
                " or a line in docs/missing-citations.txt"
            )
        if name not in funcs:
            continue
        done = is_complete(root, name, funcs)
        if done and name in gaps:
            errors.append(f"{name}: is complete; remove its line from docs/missing-citations.txt")
        if not done and name not in gaps:
            errors.append(f"{name}: is not complete; add it to docs/missing-citations.txt")
    for name in gaps:
        if name not in public:
            errors.append(f"{name}: gap name is not a public function in src/")
        if name not in first:
            errors.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt;"
                " the list only gets shorter"
            )
    return errors


def check(root: Path) -> list[str]:
    """Return the list of errors."""
    works, funcs, gaps, first = load(root)
    public = scan(root)
    errors = []
    for name, entry in funcs.items():
        errors += check_entry(root, name, entry, (public, works))
    errors += check_lists(root, public, funcs, (gaps, first))
    level = read_levels(works, funcs)
    for path in sorted((root / "spec").glob("*.yaml")):
        errors += check_spec_file(path, works, level)
    for rel, text in render(root, (works, funcs, gaps), public).items():
        path = root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{rel}: differs from the generated text; {HOW}")
    return errors


def cite(work: dict) -> str:
    """Return one plain citation line for a work."""
    parts = [
        "; ".join(work.get("authors", [])),
        f"({work.get('year', '')})",
        work.get("title", "") + ",",
    ]
    where = work.get("container") or work.get("publisher", "")
    if where:
        vol = work.get("volume", "")
        if vol and work.get("issue"):
            vol += f"({work['issue']})"
        pages = f", {work['pages']}" if work.get("pages") else ""
        parts.append(" ".join(x for x in (where, vol) if x) + pages)
    doi = f", doi `{work['doi']}`" if work.get("doi") else ""
    return " ".join(parts).rstrip(",") + doi + "."


def read_words(work_key: str, funcs: Table) -> str:
    """Return the read state of a work in plain words."""
    refs = [r for e in funcs.values() for r in e.get("refs", []) if r.get("work") == work_key]
    reads = {r.get("read") for r in refs}
    if "direct" in reads:
        return "Read directly by the author of an entry."
    if "via" in reads:
        return "Taken from another work that was read."
    return (
        "Nobody read this work for this library. Its data come from the register;"
        " the work is named as the place where the method is published."
    )


def bib_text(works: Table) -> str:
    """Return the BibTeX file."""
    out = []
    for key in sorted(works):
        work = works[key]
        kind = {"paper": "article", "book": "book"}.get(str(work.get("kind")), "misc")
        journal = "journal" if kind == "article" else "series"
        out.extend(
            (
                f"@{kind}{{{key},",
                "  author = {" + " and ".join(work.get("authors", [])) + "},",
                "  title = {" + work.get("title", "") + "},",
                f"  year = {{{work.get('year', '')}}},",
            )
        )
        fields = (("container", journal), ("volume", "volume"), ("issue", "number"))
        fields += (("pages", "pages"), ("publisher", "publisher"), ("edition", "edition"))
        fields += (("doi", "doi"), ("url", "url"))
        out.extend(f"  {bib} = {{{work[f]}}}," for f, bib in fields if work.get(f))
        out.append("}\n")
    return "\n".join(out)


def page_text(works: Table, funcs: Table, gaps: dict[str, str]) -> str:
    """Return the bibliography page."""
    out = ["# Sources and methods\n"]
    out.extend(
        (
            "Each public function names where its method comes from.",
            "A gap stays visible until it is closed.\n",
            "## Works\n",
        )
    )
    for key in sorted(works):
        users = sorted(
            n for n, e in funcs.items() if any(r.get("work") == key for r in e.get("refs", []))
        )
        out.append(f"### {key}\n\n{cite(works[key])}\n")
        out.extend(
            (
                f"Publication data checked: {works[key].get('checked', 'no')}.",
                read_words(key, funcs) + "\n",
            )
        )
        if users:
            out.append("Functions: " + ", ".join(f"`{n}`" for n in users) + ".\n")
    out.extend(("## Gaps\n", "A function in this list has no complete source or derivation yet.\n"))
    out.extend(f"- `{n}`: {gaps[n]}" for n in sorted(gaps))
    return "\n".join(out) + "\n"


def refs_text(name: str, entry: dict, gaps: dict[str, str]) -> list[str]:
    """Return the lines of the `# References` part of a rustdoc comment."""
    lines = ["", "# References", ""]
    if entry.get("kind") == "same-as":
        lines.append(f"- Same method as `{entry['of']}`.")
    else:
        lines.append(f"- Method: `{entry['method']}`.")
    for ref in entry.get("refs", []):
        loc = ref.get("locator", "missing")
        via = f", via `{ref['via']}`" if ref.get("via") else ""
        lines.append(f"- `{ref['work']}` ({ref['role']}), locator {loc}, read: {ref['read']}{via}.")
    if name in gaps:
        gap = re.sub(r"(?<!`)\b(\w+_\w+(?:::\w+)*)\b(?!`)", r"`\1`", gaps[name])
        lines.append(f"- Gap: {gap}.")
    return lines


def edit_doc(src: list[str], idx: int, new: list[str]) -> None:
    """Replace the `# References` part of the doc comment above line idx."""
    top = idx
    while top > 0 and src[top - 1].strip().startswith("#["):
        top -= 1
    start = top
    while start > 0 and src[start - 1].lstrip().startswith("///"):
        start -= 1
    indent = src[idx][: len(src[idx]) - len(src[idx].lstrip())]
    doc = src[start:top]
    cut = next((i for i, x in enumerate(doc) if x.strip() == "/// # References"), None)
    if cut is not None:
        doc = doc[: cut - 1] if cut > 0 and doc[cut - 1].strip() == "///" else doc[:cut]
    doc += [f"{indent}///{(' ' + x) if x else ''}" for x in new]
    src[start:top] = doc


def rustdoc_files(root: Path, reg: tuple, public: dict) -> dict[str, str]:
    """Return {path: text} of the Rust files with their `# References` parts."""
    _, funcs, gaps = reg
    by_file: dict[str, list[tuple[int, str]]] = {}
    for name, (rel, idx) in public.items():
        if name in funcs:
            by_file.setdefault(rel, []).append((idx, name))
    out = {}
    for rel, items in by_file.items():
        src = (root / rel).read_text(encoding="utf-8").splitlines()
        for idx, name in sorted(items, reverse=True):
            edit_doc(src, idx, refs_text(name, funcs[name], gaps))
        out[rel] = "\n".join(src) + "\n"
    return out


def readme_text(root: Path, reg: tuple, public: dict) -> str:
    """Return the README with the line of true counts."""
    _, funcs, gaps = reg
    done = sum(1 for n in public if n in funcs and is_complete(root, n, funcs))
    line = (
        f"**Sources and methods:** {done} of {len(public)} public functions have a complete"
        f" source or derivation, {len(gaps)} are listed as gaps;"
        " see [the bibliography](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/bibliography.md)."
    )
    text = (root / "README.md").read_text(encoding="utf-8")
    pattern = r"^\*\*Sources and methods:\*\*.*$"
    if re.search(pattern, text, re.MULTILINE):
        return re.sub(pattern, lambda _: line, text, flags=re.MULTILINE)
    footer = "\n---\n**[justanyone.com]"
    if footer in text:
        return text.replace(footer, "\n" + line + "\n" + footer, 1)
    return text.rstrip("\n") + "\n\n" + line + "\n"


def render(root: Path, reg: tuple, public: dict) -> dict[str, str]:
    """Return {relative path: text} of every generated file. reg is (works, funcs, gaps)."""
    works, funcs, gaps = reg
    out = {
        "docs/bibliography/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(works, funcs, gaps),
    }
    out.update(rustdoc_files(root, reg, public))
    page = root / "docs" / "pages" / "functions.md"
    if page.is_file():
        out["docs/pages/functions.md"] = page_sources(page.read_text(encoding="utf-8"), funcs, gaps)
    if (root / "README.md").is_file():
        out["README.md"] = readme_text(root, reg, public)
    return out


def sources_line(name: str, entry: dict, gaps: dict[str, str]) -> str:
    """Return the Sources line of one function section."""
    if entry.get("kind") == "same-as":
        line = f"**Sources:** same method as `{entry['of']}`."
    else:
        works = ", ".join(sorted({r["work"] for r in entry.get("refs", [])})) or "none"
        file, _, anchor = entry["method"].partition("#")
        link = f"[{file}](../methods/{file.split('/')[-1]}#{anchor})"
        line = f"**Sources:** method in {link}; works named: {works}."
    return line + (f" Gap: {gaps[name]}." if name in gaps else "")


def page_sources(text: str, funcs: Table, gaps: dict[str, str]) -> str:
    """Put a Sources line into each function section of the functions page."""
    parts = re.split(r"(?m)^(?=### )", text)
    for i, part in enumerate(parts):
        found = re.match(r"### (\S+)", part)
        if not found or found.group(1) not in funcs:
            continue
        name = found.group(1)
        body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n\n?", "", part).rstrip("\n")
        line = sources_line(name, funcs[name], gaps)
        if re.search(r"(?m)^\*\*Method:\*\*", body):
            body = re.sub(
                r"(?m)^(\*\*Method:\*\*.*)$",
                lambda m, text=line: m.group(1) + "\n\n" + text,
                body,
                count=1,
            )
        else:
            body += "\n\n" + line
        parts[i] = body + "\n\n"
    return "".join(parts).rstrip("\n") + "\n"


def main(argv: list[str]) -> int:
    """Run the command that argv names."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        works, funcs, gaps, _ = load(root)
        for rel, text in render(root, (works, funcs, gaps), scan(root)).items():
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
