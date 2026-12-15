Implement the assigned XLL discrepancy and replay row within the existing ABI and registration design.
Read PLAN.md and repository rules before implementation; add replay checks before UDF changes.
Keep changes in the named XLL files, plus this required worker record.
Run focused harness checks and the configured gate; record limitations and replay counts.
Replay parser written first; existing native stream has 45 functions, with two batch functions outside this row. Building shared checked shapes for the 39 additions.
Added all 43 registration rows (four existing plus 39); shared wrappers check scalar integers and coerce ranges. Next connect replay calls and compile with strict flags.
Connected replay through typed GetProcAddress pointers, retaining original error checks. Cross-target C library build started; strict C compilation is the first focused check.
Strict C compile passed. Initial manual link lacked Rust native system libraries; resolving from cargo's declared native-static-libs. Full gate is running in parallel.
- 2026-12-15T02:11:25Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: docs/worker-notes/demand-fb5f2d8a7d4a4d8a8d8bfd80c5f8a6dc.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
Resolved native link library list; static analysis requested smaller replay helpers and uniform output contexts, now refactored. The permitted include exception is documented in tools/lint/baseline.txt. Wine initially could not create its server under /run/user/1000; testing a short runtime path.
Second lint pass isolated registration macro complexity; replaced with a registration table loop. Replay runtime remains blocked by the installed Wine launcher's /run/user/1000 server directory; checking available binary entry points without reading external source.
Focused clang-tidy now reports no project errors and lint-baseline validation passes. Both installed Wine entry points still fail before loading the harness because their server path is outside writable roots; investigating prefix metadata.
Wine cannot start within this sandbox. Added a temporary, uncommitted Linux loader shim to exercise the identical harness against the host C static library; static analysis remains part of the real Windows cross-build checks.
Host harness reached embedded-lattice error rows and found mismapped bounds; investigating those explicit error cases. Full gate has advanced into Rust tests. Runtime replay still needs timing reduction for the 458 MB stream.
Host replay completed 115786 rows and exposed 21 empty-range error mismatches. Passing empty coerced rows to the C API preserves its error ordering; added per-function replay caching and explicit >2^53 checks for every UDF.
Host replay now passes all 37070 representable registered calls, with 26930 exact-range skips and 146 unregistered batch rows; 115786 total stream rows, zero differences, about 6 seconds. Added >2^53 checks to every shape and retained the old malformed-range checks.
The new harness fails against the original four-UDF DLL, naming missing functions, and passes against the completed implementation. Added a C-bit comparison for a Sobol batch spill above 1000 cells; final strict Windows cross-link and lint checks are running.
Final GCC analyzer flagged workspace allocation sizes derived from checked doubles; split the integer allocation count from calloc as its diagnostic requests. Host replay passes in 6.5 seconds; the full gate is still compiling/running no_std tests.
Native replay and a 1024-cell batch spill pass; missing-result and original-DLL checks fail as required. GCC allocation analysis now uses bounded IEEE integer decoding; final cross-build verification continues as the full gate reaches Go lint.
