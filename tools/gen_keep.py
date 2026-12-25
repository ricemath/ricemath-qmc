"""Make python/pyo3/src/keep.rs from the C header, or check that the file is current (--check)."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qmc.h"
TARGET = ROOT / "python/pyo3/src/keep.rs"
NAME = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_qmc_\w+)\(", re.MULTILINE)


def names() -> list[str]:
    """Return the sorted names of the functions that the header declares."""
    found = sorted(set(NAME.findall(HEADER.read_text(encoding="utf-8"))))
    if not found:
        sys.exit("gen_keep: no function in the header")
    return found


def render() -> str:
    """Return the text of keep.rs."""
    items = ",\n".join(f"    AtomicPtr::new(capi::{n} as *mut ())" for n in names())
    return f"""// Copyright (c) 2026 Kevin J. Rice
//! Keeps every exported C function in the module file. Made by `tools/gen_keep.py`: do not edit.
//!
//! The ctypes layer can then find the C functions in the module file, so a source package needs no
//! built C library.

use core::sync::atomic::AtomicPtr;
use ricemath_qmc_capi as capi;

/// One pointer to each exported C function.
#[used]
pub(crate) static KEEP: [AtomicPtr<()>; {len(names())}] = [
{items},
];
"""


def main() -> None:
    """Write the file, or compare it with --check."""
    text = render()
    if "--check" in sys.argv[1:]:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            sys.exit("gen_keep: python/pyo3/src/keep.rs is not current; run tools/gen_keep.py")
        return
    TARGET.write_text(text, encoding="utf-8")


main()
