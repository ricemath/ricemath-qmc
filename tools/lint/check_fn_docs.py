"""Check public-function rustdoc sections using only the standard library.

Run with no arguments to check src/**/*.rs, or pass Rust source files for tests.
Comments and literals are masked before looking for function declarations.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKENS = re.compile(
    r'//[^\n]*|/\*|r(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
ATTRIBUTE = re.compile(r"#\s*\[(?:[^\[\]]|\[[^\[\]]*\])*\]")


def blank(text: str) -> str:
    """Mask text without changing offsets or line numbers."""
    return re.sub(r"[^\n]", " ", text)


def comment_end(source: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    for token in re.finditer(r"/\*|\*/", source[start + 2 :]):
        depth += 1 if token[0] == "/*" else -1
        if depth == 0:
            return start + 2 + token.end()
    return len(source)


def code_only(source: str) -> str:
    """Mask comments and string or character literals, including raw strings."""
    parts = []
    position = 0
    while match := TOKENS.search(source, position):
        end = comment_end(source, match.start()) if match[0] == "/*" else match.end()
        parts.extend((source[position : match.start()], blank(source[match.start() : end])))
        position = end
    parts.append(source[position:])
    return "".join(parts)


def headings(source: str, code: str, start: int) -> set[str]:
    """Read attached line docs, allowing attributes and ignoring fenced examples."""
    prefix = code[:start]
    for attribute in ATTRIBUTE.finditer(prefix):
        prefix = prefix[: attribute.start()] + blank(attribute[0]) + prefix[attribute.end() :]
    boundary = len(prefix.rstrip())
    sections = set()
    fence = ""
    for line in source[boundary:start].splitlines():
        if not (match := re.match(r"\s*///(?!/)(.*)$", line)):
            continue
        text = match[1].strip()
        if marker := re.match(r"(`{3,}|~{3,})", text):
            if not fence:
                fence = marker[0]
            elif marker[0][0] == fence[0] and len(marker[0]) >= len(fence):
                fence = ""
        elif not fence and text.startswith("# "):
            sections.add(text)
    return sections


def returns_result(code: str, start: int) -> bool:
    """Check the return type after the balanced function parameter list."""
    # Skip generic bounds, which may themselves contain function parentheses.
    depth = 0
    for opening in range(start, len(code)):
        char = code[opening]
        if char == "<":
            depth += 1
        elif char == ">" and code[opening - 1] != "-":
            depth -= 1
        elif char == "(" and depth == 0:
            break
    else:
        return False
    depth = 0
    for position in range(opening, len(code)):
        char = code[position]
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return bool(re.match(
                    r"\s*->\s*(?:::\s*)?(?:\w+\s*::\s*)*Result\s*<",
                    code[position + 1 :],
                ))
    return False


def check(path: Path) -> tuple[list[str], int]:
    """Return diagnostics and the number of public functions checked in a file."""
    source = path.read_text(encoding="utf-8")
    code = code_only(source)
    errors = []
    functions = list(FUNCTION.finditer(code))
    for function in functions:
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(code, function.end()):
            required.append("# Errors")
        found = headings(source, code, function.start())
        missing = [section for section in required if section not in found]
        if missing:
            line = source.count("\n", 0, function.start()) + 1
            errors.append(f"{path}:{line}: {function[1]}: missing {', '.join(missing)}")
    return errors, len(functions)


def main() -> int:
    """Check the crate or explicitly supplied source files; fail on missing sections."""
    paths = (
        [Path(arg) for arg in sys.argv[1:]]
        if len(sys.argv) > 1
        # Generated forms inherit the documentation of their plain functions.
        else sorted(p for p in (ROOT / "src").rglob("*.rs") if "generated" not in p.parts)
    )
    errors = []
    count = 0
    for path in paths:
        diagnostics, functions = check(path)
        errors.extend(diagnostics)
        count += functions
    for error in errors:
        print(error)
    if errors:
        return 1
    print(f"check_fn_docs: {count} public functions, all required sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
