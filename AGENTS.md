# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points Q1 to Q11, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, scipy and numpy for the oracle; no text source
   was read for the definitions). To add a source: check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
   Write "the formula is published in ...". Do not write that a paper makes a work public domain.
3. No upstream code is ported. Write the Rust code new from the definitions in `PLAN.md`, the stub docs and
   the specs. `scipy.stats.qmc` is a source of reference values only: do not read its code and do not write
   its code from memory. The direction numbers of Joe and Kuo are not used and not read (licence not checked).
4. Dependencies of the library: none (PLAN.md, design point Q1), except that the library may also depend on the shared number crate (alias `num_core`), the checked copy in `vendor/generated/num-core/`. No other dependency, no dev-dependency and no
   other ricemath crate without the owner's approval.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) and the tables `src/generated/primes.rs` and `src/generated/sobol.rs` are made
   by `tools/oracle/gen_fixtures.py` from the definitions in `tools/oracle/oracle.py`. Never type a fixture
   value.
2. Rows may not change `tests/fixtures/`, `src/generated/`, `tools/` or `tests/common/`. If a fixture looks
   wrong, or a fixture row cannot be met with the stated method, report it in the commit message as `PLAN.md`
   ("Fixture rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file, of the generated tables and of the generator
   sources. `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O (exact integers, mpmath at 50 digits) and
   route X (scipy, Python floats) share no code with the crate. Route P is defined in the helpers of
   `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy versions and the
   date. The tolerance of each row is in the row (`ulps` 0: bit for bit; `k` of a discrepancy); the rules are
   in the header and in the helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, numpy and scipy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec files (`spec/<name>.yaml`). It adds nothing to `src/lib.rs`,
   `src/float.rs`, `src/error.rs`, `src/exact.rs`, `src/hash.rs`, `src/radical.rs`, `src/halton.rs`,
   `src/generated/`, `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the
   crate-internal helpers of those files.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C and WebAssembly boundaries, each time with a `// SAFETY:` comment; the core crate forbids unsafe code by default; the optional `simd` feature permits intrinsics only in `src/simd/`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait, not the float methods of
   `std`. Test files in `tests/` may use `std`.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. In the seed every citation is `read: none`: the authors (van der Corput, Halton,
   Hammersley, Kocis and Whiten, Korobov, Hlawka, Sloan and Joe, Cranley and Patterson, Owen, Sobol, Bratley
   and Fox, Warnock, Hickernell, Zhou, Fang and Ning, Steele, Lea and Flood) are named by author and year only.
3. A new public function comes with its entry in `docs/bibliography/functions.toml` and its section in
   `docs/methods/<module>.md`, or a line in `docs/missing-citations.txt` with the reason. `tools/gate.sh` runs
   `python3 -I tools/bibliography.py --check`; run `--write` to make the generated files. See
   `docs/bibliography/README.md`.

## 5. Quality rules

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when docs/number-forms.tsv exists.

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. A point function computes an
   exact fraction and truncates it (design point Q2), so its results are the same bits on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only with the specific linter named and an explanation comment, and write `T(x*y) + z` where a product feeds a sum.

8. The Perl dist `perl/` (Math::RiceMath::Qmc) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.qmc`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `QMC`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The Java binding rows edit `java/`, `tools/gate.sh`, the user-page checker and the user pages named by the task. They use Java 22 FFM with no third-party Java dependency, compile with all warnings as errors, and run plain Java main programs and warning-free Javadoc in the gate.

The C# binding rows edit `csharp/`, `tools/gate.sh`, the user-page checker and the user pages named by the task. They use `net10.0` with source-generated P/Invoke and no third-party package, build with warnings as errors and no package source, and run a console test program in the gate. Build output goes under `target/`.

The folders `kotlin/`, `php/`, `swift/` and `vb/` each hold their package, its tests, its page and its own `gate.sh` (`tools/gate.sh` runs it when it exists). A task of one language changes only its folder and its generator in `tools/`.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/exact.rs` | The float trait, the error type, the exact core `truncate_ratio` and `unit_from_fixed` (seed; rows do not edit) |
| `src/hash.rs`, `src/radical.rs`, `src/halton.rs` | `mix64`, `dimension_seed`, the radical inverse, van der Corput, Halton (seed; crate-internal `digits_reversed`) |
| `src/generated/primes.rs`, `src/generated/sobol.rs` | The 1000 primes and the Sobol table (generated; in the MANIFEST) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader, replay helpers and property helpers (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The definitions (`oracle.py`) and the fixture generator |
| `spec/` | One spec per function group |
| `docs/` | Generated reports (made by rows) |

## C library error details
The last argument of each fallible C export is a caller-owned detail pointer; null is allowed.
`rm_qmc_error_kind`, `rm_qmc_error_kind_name` and `rm_qmc_version` have no detail argument.
Carry errors as `Fault`; each export ends with `finish`, after panic catching.
Check nulls, convert, call the core, write successful outputs, then write details and return.
The code identifies the C argument; `field` preserves the core name.
Use one detail struct per call in progress; the library stores no error state.

9. The Ada crate `ada/` (Alire crate `ricemath_qmc`, Ada 2022) ports the public API; Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`) and do not edit the Ada steps of `tools/gate.sh`. They keep those steps green. An error is a value, not an exception. A unit with float arithmetic has `SPARK_Mode => Off` with a one-line reason. A lint exception is `pragma Warnings (Off, "text", Reason => "why")` or `pragma Annotate (GNATcheck, Exempt_On, "Rule", "why")`, each with a reason and the specific rule named. The build folder is `target/ada` (variable `RICEMATH_ADA_OBJ`).

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
A Rust test that reads a joined file gets its text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR): no `include_str!` and no read_to_string of a joined file, because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
