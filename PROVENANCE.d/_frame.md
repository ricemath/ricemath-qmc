# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | Owner-approved 2026-12-04 | interoperability facts only; SDK files not used | no source text read in this offline row | Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle of the discrepancies (route O), imported by `tools/oracle/oracle.py` |
| scipy (`scipy.stats.qmc`) | 1.16.3 | BSD-3-Clause | documentation | route X values (`Halton`, `Sobol`, `discrepancy`); source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the second implementation of the scrambling (`uint64`) and the float mirror of the discrepancies in the generator |
| van der Corput (1935); Halton (1960); Hammersley (1960) | as published | not code | text | the radical inverse and the Halton and Hammersley points; not read for the seed (`read: none`) |
| Kocis and Whiten (1997) | as published | not code | text | the leaped Halton sequence; not read (`read: none`) |
| Korobov (1959); Hlawka (1962); Sloan and Joe (1994); Cranley and Patterson (1976) | as published | not code | text | lattice rules, the Korobov vector, the shift; not read (`read: none`) |
| Owen (1995) | as published | not code | text | nested uniform scrambling; not read (`read: none`); the hash form here is this crate's own |
| Sobol (1967); Bratley and Fox (1988) | as published | not code | text | the Sobol sequence and the recurrence of the direction numbers; not read (`read: none`) |
| Warnock (1972); Hickernell (1998); Zhou, Fang and Ning (2013) | as published | not code | text | the L2-star, centered, wrap-around and mixture discrepancies; not read (`read: none`) |
| Steele, Lea and Flood (2014) | as published | not code | text | the SplitMix64 output step used as `mix64`; not read (`read: none`) |
<!-- parts -->

The Rust code is written new from the definitions in `PLAN.md` and the stub docs. No upstream code is ported.
The formulas of the four discrepancies were written from the mathematics and then compared with the values of
`scipy.stats.qmc.discrepancy` (agreement within `1e-9` of the scale for every fixture set); the scipy code was
not read.

Not used, waiting for the owner: the direction numbers of Joe and Kuo (named by the plan as a source, "BSD-style,
check"). Their data file was not read and its licence is not checked. Release 0.1 uses the crate's own direction
numbers (`PLAN.md`, design point Q8).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of scipy.stats.qmc or of another quasi-Monte Carlo library while writing this repository.
Nothing was downloaded.

## Citations

Each citation has a source, a locator and a read value. The literature locators are `missing`. No source text was read for the definitions.

| Source | Used for | Locator | Read |
|---|---|---|---|
| van der Corput (1935); Halton (1960); Hammersley (1960) | radical inverse, Halton and Hammersley points | missing | none |
| Kocis and Whiten (1997) | leaped Halton sequence | missing | none |
| Korobov (1959); Hlawka (1962); Sloan and Joe (1994) | lattice rules and Korobov vectors | missing | none |
| Cranley and Patterson (1976) | random shift of a lattice | missing | none |
| Owen (1995) | nested uniform scrambling | missing | none |
| Sobol (1967); Bratley and Fox (1988) | Sobol sequence and direction number recurrence | missing | none |
| Warnock (1972); Hickernell (1998); Zhou, Fang and Ning (2013) | L2-star, centered, wrap-around and mixture discrepancies | missing | none |
| Steele, Lea and Flood (2014) | SplitMix64 output step (`mix64`) | missing | none |
| scipy 1.16.3 (`scipy.stats.qmc`) | reference values only | not applicable | none (source not read) |
| mpmath 1.3.0; numpy 2.3.5 | exact values at 50 digits; second implementation in the generator | documentation | documentation |

Joe and Kuo direction numbers are not used and not read. Their licence check is pending.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
