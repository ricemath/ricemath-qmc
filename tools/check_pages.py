"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Use `--self-test` to run the built-in cases.
"""
import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-qmc/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    [f"[Rust]({BASE}README.md)", f"[Go]({BASE}go/README.md)", f"[Python]({BASE}python/README.md)",
     f"[JavaScript and TypeScript]({BASE}wasm/js/README.md)", f"[C]({BASE}docs/c-api.md)",
     f"[R]({BASE}r/README.md)", f"[Perl]({BASE}docs/perl.md)",
     f"[Java]({BASE}java/README.md)", f"[Ada]({BASE}docs/ada.md)",
     f"[Kotlin]({BASE}kotlin/README.md)", f"[Fortran]({BASE}fortran/README.md)",
     f"[COBOL]({BASE}cobol/README.md)",
     f"[MATLAB and Octave]({BASE}docs/matlab.md)",
     f"[C# and .NET]({BASE}csharp/README.md)",
     f"[Excel]({BASE}docs/excel.md)",
     f"[PHP]({BASE}php/README.md)", f"[Swift]({BASE}swift/README.md)",
     f"[Visual Basic]({BASE}vb/README.md)"])
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n"
    "<!-- user-page -->")
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["java/README.md", "csharp/README.md", "README.md", "python/README.md", "wasm/js/README.md",
         "go/README.md", "fortran/README.md",
         "r/README.md", "cobol/README.md", "kotlin/README.md", "php/README.md",
         "swift/README.md", "vb/README.md", "docs/*.md",
         "docs/pages/*.md"]
SPECIAL = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"


def key(name: str) -> str:
    """Compare names without case, `_`, `::`, and a `new` prefix or suffix (Go, Rust)."""
    k = re.sub(r"[^a-z0-9]", "", name.lower())
    for part in ("new",):
        if k.startswith(part) and len(k) > 3:
            k = k[3:]
        elif k.endswith(part) and len(k) > 3:
            k = k[:-3]
    return k


def sections(text: str) -> list[tuple[str, str]]:
    """Return a list of (title, body) for each header of level 2 to 6."""
    parts = re.split(r"^(#{2,6}) +(.*)$", text, flags=re.MULTILINE)
    return [(parts[i + 1].strip().strip("`"), parts[i + 2]) for i in range(1, len(parts) - 2, 3)]


def plain(body: str) -> str | None:
    """Give the 'In plain words' paragraph of a section, with single white space, or None."""
    m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, flags=re.DOTALL)
    return " ".join(m.group(1).split()) if m and m.group(1).strip() else None


def banned_faults(text: str) -> list[str]:
    """Banned text outside a last `## Technical notes` section."""
    head, tech = text, re.search(r"^## Technical notes\s*$", text, flags=re.MULTILINE)
    if tech and not re.search(r"^## ", text[tech.end():], flags=re.MULTILINE):
        head = text[:tech.start()]
    return [f"banned text: {w}" for w in BANNED if w.lower() in head.lower()]


def function_faults(text: str, funcs: list[str], ref: dict[str, str]) -> list[str]:
    """Faults in the function sections of a page."""
    errs, found, wanted = [], set(), {key(f) for f in funcs}
    for title, body in sections(text):
        k = key(title)
        if k in wanted:
            found.add(k)
            if plain(body) != ref.get(k):
                errs.append(f"the In plain words paragraph of {title} differs from functions.md")
    left = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, flags=re.MULTILINE):
        left |= {key(n) for n in re.findall(r"[\w:]+", m.group(1).replace("`", ""))}
    errs += [f"no section for {f} and no 'Not in this language' line names it"
             for f in funcs if key(f) not in found and key(f) not in left]
    return errs


FIELDS = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]


def field_faults(text: str) -> list[str]:
    """Each `###` section of a function page needs the seven bold fields."""
    errs = []
    pattern = r"^### +(.*?)\n(.*?)(?=^#{1,6} |\Z)"
    for title, body in re.findall(pattern, text, flags=re.MULTILINE | re.DOTALL):
        errs += [f"{title.strip('`')} has no **{f}:** field"
                 for f in FIELDS if f"**{f}:**" not in body]
    return errs


def check_page(name: str, text: str, funcs: list[str], ref: dict[str, str]) -> list[str]:
    """Return the list of faults of one page. `ref` maps a function key to its plain words."""
    text = text.replace("\r\n", "\n")
    if MARK not in text:
        return []
    base, errs = name.rsplit("/", 1)[-1], []
    if LANGUAGES not in text.split("\n"):
        errs.append("the Languages line is missing or changed")
    if base in ("matlab.md", "excel.md"):
        errs += field_faults(text)
    if FOOTER not in text:
        errs.append("the footer text is missing or changed")
    if base not in SPECIAL and not re.search(r"^## Release notes\s*$", text, flags=re.MULTILINE):
        errs.append("## Release notes is missing")
    errs += banned_faults(text)
    if base not in SPECIAL and PREP not in text:
        errs += function_faults(text, funcs, ref)
    return [f"{name}: {e}" for e in errs]


def check_reference(text: str, funcs: list[str]) -> tuple[list[str], dict[str, str]]:
    """Check functions.md: one `###` header and one plain paragraph for each function."""
    errs, ref, heads = [], {}, {}
    for title, body in sections(text):
        heads[key(title)] = body
    for f in funcs:
        body = heads.get(key(f))
        if body is None:
            errs.append(f"docs/pages/functions.md: no ### header for {f}")
        elif plain(body) is None:
            errs.append(f"docs/pages/functions.md: no In plain words paragraph for {f}")
        else:
            ref[key(f)] = plain(body)
    return errs, ref


def check_construction(text: str) -> list[str]:
    """Check that under-construction.md has a section or the one sentence."""
    if "\n## " in text or "Each language has its own page." in text:
        return []
    return ["docs/pages/under-construction.md: no section and no closing sentence"]


def run(root: Path) -> list[str]:
    """Check all the pages under the repository `root` and return the faults."""
    # Public function names at the crate root, from the `pub use` lines, plus SobolTable::new.
    lib = (root / "src/lib.rs").read_text()
    funcs = [n for m in re.finditer(r"pub use [\w:]+::(\{[^}]*\}|\w+);", lib)
             for n in re.findall(r"\w+", m.group(1)) if re.fullmatch(r"[a-z][a-z0-9_]*", n)]
    # Generated forms inherit the plain function's page and language coverage.
    generated = {n for p in (root / "src/generated").glob("*.rs")
                 for n in re.findall(r"^pub fn (\w+)", p.read_text(), flags=re.MULTILINE)}
    funcs = [n for n in funcs if n not in generated]
    funcs.append("SobolTable::new")
    ftext = (root / "docs/pages/functions.md").read_text()
    errs, ref = check_reference(ftext, funcs)
    errs += check_page("docs/pages/functions.md", ftext, funcs, ref)
    errs += check_construction((root / "docs/pages/under-construction.md").read_text())
    seen = set()
    for pattern in PAGES:
        for p in sorted(root.glob(pattern)):
            if p not in seen and p.is_file():
                seen.add(p)
                errs += check_page(str(p.relative_to(root)), p.read_text(), funcs, ref)
    return errs


def self_test() -> None:
    """Run the built-in cases."""
    funcs = ["alpha_one", "beta_two", "SobolTable::new"]
    ref = {key(f): f"Plain {i}." for i, f in enumerate(funcs)}
    fn = "".join(f"### {n}\n\n**In plain words:** {ref[key(n)]}\n\n"
                 for n in ("AlphaOne", "betaTwo", "NewSobolTable"))
    good = f"# T\n\n{LANGUAGES}\n\n{fn}## Release notes\n\nNone.\n\n{FOOTER}\n"
    assert not check_page("p.md", "no marker here fixture", funcs, ref)
    assert not check_page("p.md", good, funcs, ref)
    bad = {
        "the Languages line": good.replace(LANGUAGES, "**Languages:** none"),
        "footer": good.replace("Copyright (c) 2026", "Copyright"),
        "Release notes": good.replace("## Release notes", "## News"),
        "banned text: fixture": good.replace("None.", "A fixture."),
        "differs": good.replace("Plain 1.", "Other words."),
        "no section for beta_two": good.replace("### betaTwo", "### other"),
        "no section for": good.replace("### NewSobolTable", "### other"),
    }
    for want, text in bad.items():
        got = check_page("p.md", text, funcs, ref)
        assert any(want in e for e in got), (want, got)
        assert all(e.startswith("p.md:") for e in got), (want, got)
    left = good.replace("### betaTwo", "### other") + "\nNot in this language: beta_two\n"
    assert not check_page("p.md", left.replace(FOOTER + "\n", "") + FOOTER + "\n", funcs, ref)
    tech = good.replace(FOOTER, "## Technical notes\n\nThe mutants run.\n\n" + FOOTER)
    assert not check_page("p.md", tech, funcs, ref)
    notlast = tech + "\n## After\n"
    assert any("mutants" in e for e in check_page("p.md", notlast, funcs, ref))
    errs, _ = check_reference(fn.replace("### betaTwo", "### x"), funcs)
    assert len(errs) == 1, errs
    assert "beta_two" in errs[0]
    errs, _ = check_reference(fn.replace("**In plain words:** Plain 0.", ""), funcs)
    assert len(errs) == 1, errs
    assert "alpha_one" in errs[0]
    assert check_construction("")
    assert not check_construction("Each language has its own page.")
    page = good.replace(fn, "")
    assert any("no section for" in e for e in check_page("kotlin/README.md", page, funcs, ref))
    prep = page.replace("# T\n", f"# T\n\n{PREP}\n")
    assert not check_page("kotlin/README.md", prep, funcs, ref)
    assert any("Release notes" in e for e in check_page(
        "vb/README.md", prep.replace("## Release notes", "## News"), funcs, ref))
    print("check_pages self-test: ok")


def main() -> int:
    """Run the self-test or the check and return the exit status."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    errs = run(Path(__file__).resolve().parent.parent)
    for e in errs:
        print(e)
    print("check_pages: " + ("FAILED" if errs else "ok"))
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
