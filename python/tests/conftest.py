# Copyright (c) 2026 Kevin J. Rice
"""Find the source package pyrmathqmc and the C library of the repository build for pytest.

An environment value RICEMATH_QMC_LIB has priority.
"""

import os
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]

if str(REPO / "python") not in sys.path:
    sys.path.insert(0, str(REPO / "python"))
_C_LIBRARY = REPO / "target" / "release" / "libricemath_qmc_capi.so"
if "RICEMATH_QMC_LIB" not in os.environ and _C_LIBRARY.is_file():
    os.environ["RICEMATH_QMC_LIB"] = str(_C_LIBRARY)
