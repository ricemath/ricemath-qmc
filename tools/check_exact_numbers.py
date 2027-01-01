# Exact numbers use integer fractions; cited marks measured values, exact-ok marks limits or tables.
"""Reject rounded decimal text in the hand-written Rust scope, using no float arithmetic."""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NONCODE = re.compile(
    r"(?P<block>/\*)|(?P<line>//[^\n]*)|"
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")|'
    r'(?P<string>"(?:\\[\s\S]|[^"\\])*")|'
    r"(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
)
BLOCK_EDGE = re.compile(r"/\*|\*/")
NUMBER = re.compile(
    r"(?P<identifier>[^\W\d]\w*)|"
    r"(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?)|"
    r"(?P<number>[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f32|f64|[iu](?:8|16|32|64|128|size))?)"
)
MARK = re.compile(r"^(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)$")
TEST_START = re.compile(r"^[ \t]*#\[cfg\(test\)\][ \t]*$", re.MULTILINE)


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, counting nested comments."""
    depth = 1
    for match in BLOCK_EDGE.finditer(text, start):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return match.end()
    return len(text)


def hidden_end(text: str, match: re.Match[str]) -> int:
    """Find a non-code token's end, including raw strings and nested comments."""
    if match.lastgroup == "block":
        return block_end(text, match.end())
    if match.lastgroup == "raw":
        closing = '"' + match["hashes"]
        end = text.find(closing, match.end())
        return len(text) if end == -1 else end + len(closing)
    return match.end()


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Mask literals and comments while preserving positions and line comments."""
    parts: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    while match := NONCODE.search(text, position):
        end = hidden_end(text, match)
        parts.extend(
            (text[position : match.start()], re.sub(r"[^\n]", " ", text[match.start() : end]))
        )
        if match.lastgroup == "line":
            comments[text.count("\n", 0, match.start()) + 1] = match[0][2:].strip()
        position = end
    parts.append(text[position:])
    return "".join(parts), comments


def binary_exact(literal: str) -> bool:
    """Test the reduced decimal denominator using integer factors only."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    mantissa, _, exponent = value.lower().partition("e")
    whole, _, fraction = mantissa.partition(".")
    coefficient = int(whole + fraction)
    places = len(fraction) - int(exponent or "0")
    if coefficient == 0 or places <= 0:
        return True
    while places > 0 and coefficient % 5 == 0:
        coefficient //= 5
        places -= 1
    return places == 0


def decimal_literals(code: str) -> list[str]:
    """Find decimal number tokens, excluding integer forms and tuple indices."""
    literals = []
    for match in NUMBER.finditer(code):
        if match.lastgroup != "number":
            continue
        prefix = code[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        literal = match[0]
        if re.search(r"[iu](?:8|16|32|64|128|size)$", literal):
            continue
        if "." in literal or "e" in literal.lower() or literal.endswith(("f32", "f64")):
            literals.append(literal)
    return literals


def line_mark(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Update block marks and return whether this line is exempt or malformed."""
    for kind in ("cited", "exact-ok"):
        if comment == kind + "-end":
            active.discard(kind)
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), False
    kind, reason = match.groups()
    if kind.endswith("-begin") and reason:
        active.add(kind.removesuffix("-begin"))
    return bool(active) or bool(reason), not bool(reason)


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for decimal literals and empty exemption marks."""
    code, comments = mask_noncode(text)
    cutoff = TEST_START.search(code)
    if cutoff:
        code = code[: cutoff.start()]
    errors = []
    active: set[str] = set()
    for line, content in enumerate(code.splitlines(), 1):
        exempt, malformed = line_mark(comments.get(line, ""), active)
        if malformed:
            errors.append(f"{name}:{line}: mark needs text after the colon")
        if not exempt:
            errors.extend(
                f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in decimal_literals(content)
                if not binary_exact(literal)
            )
    return errors


def self_test() -> None:
    """Exercise the accepted Rust forms and every required rejection in memory."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "3usize + 7isize + 0xff_f32 + 0b1_u64 + 0o7_u8",
        "1..=2; 1..2.5; 1.; 2.evil(); 1.0e-0; 0e-999; 1_250e-4",
        "'a'; '\\n'; '\\x30'; '\\u{30}'; b'0'; '\\''",
        'br##"0.1 " # 0.2"##; cr#"0.1"#; c"0.2"; b"0.3"',
        '"// cited-begin: x"; 0.5',
        "/* outer /* nested */ 0.1 */ 0.5",
        "// cited-begin: source\n0.1\n// cited-end\n0.5",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.5",
        "#[cfg(test)]\n// cited:",
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.3",
        '"// cited-begin: x"; 0.1',
        'r#"// cited: x"#; 0.1',
        "/* // cited-begin: x */ 0.1",
        "/* #[cfg(test)] */\n0.1",
        '"#[cfg(test)]";\n0.1',
        "1..0.1",
        "// cited:\n#[cfg(test)]\n0.1",
        "// exact-ok-begin:\n#[cfg(test)]\n0.1",
        "// cited-begin: \t",
        "// exact-ok-begin: \t",
        "0.1; // exact-ok: \t",
    )
    for text in passing:
        assert not check_text(text, "memory.rs"), text
    for text in failing:
        assert check_text(text, "memory.rs"), text
    assert check_text("\n0.3333333333333333", "memory.rs") == [
        "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every named file and reject missing or non-file scope entries."""
    errors = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or the configured scope and report diagnostics."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
