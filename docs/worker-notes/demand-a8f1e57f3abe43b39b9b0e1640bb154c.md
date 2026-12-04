I will add C error-detail ABI and value checks to the existing smoke test.
I will preserve existing checks and change only the smoke test plus these required notes.
I will verify the expected/found mutation is detected, restore it, and run the project gate.
The inherited smoke test already covers the requested ABI, values, text padding, and clearing; added output-marker checks after both NULL-detail radical errors without changing existing checks.
Focused C99 smoke passed with 384 checks. Swapping fault_of expected/found made exactly d.expected == 3 and d.found == 2 fail (exit 1); restored capi/src/lib.rs byte for byte. Next: full gate.
The gate passed C lint v1, including the sanitizer smoke execution; workspace tests are building. Diff checks show no retained library-source mutation.
Workspace tests remain in the existing cbc_generator suite; no failure has been reported. Waiting for the required full gate to finish.
- 2026-12-04T06:16:56Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-a8f1e57f3abe43b39b9b0e1640bb154c.md.
The existing cbc_generator oracle_f32 test passed (suite 83.56 s); subsequent workspace suites are passing. No new test exceeds the time limit.
- 2026-12-04T06:18:27Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-a8f1e57f3abe43b39b9b0e1640bb154c.md.
The full gate is still running existing workspace tests without a reported failure; waiting for completion before handing off.
Workspace tests and validation-report comparison passed. The gate is now exercising no_std tests, including the existing long-running oracle cases.
No_std tests continue without failures; waiting for the remaining gate steps, including the final C99 smoke run.
No_std oracle tests passed; remaining existing discrepancy suites are running with no failure reported. No further edits are needed.
No_std tests, docs, generated-header verification, and final C99 smoke passed (384 checks). Microcontroller builds were skipped because the target is absent; Go lint/tests are the remaining gate steps.
The gate stopped at Go staticcheck because its default cache is on a read-only filesystem. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE in target/ so tool caches are writable.
Gate rerun with writable tool caches is in progress; source checks are unchanged and no source fix was required for the environment failure.
C lint and sanitizer smoke passed again; the full rerun is still in existing workspace tests. Waiting for the required GATE GREEN result.
Workspace oracle tests passed on the rerun; remaining workspace tests continue without failure. Writable cache settings remain local to the gate process.
All workspace suites, C fixture replay, and C thread tests passed again. The gate rerun is progressing through report verification and no_std coverage.
Validation report matched again. No_std coverage is running on the unchanged source; awaiting the remaining checks after the cache-path correction.
No_std oracle tests passed again. Remaining existing no_std suites are running; task changes remain limited to smoke checks and required worker notes.
The rerun reached the last no_std discrepancy suite without failure; waiting for final C and Go checks with writable caches.
Writable caches resolved the staticcheck failure; Go linters report zero issues. C99 smoke again passed 384 checks. Go race tests and benchmarks are running.
Go race tests and benchmarks remain in progress without failure output; all earlier gate steps passed. Waiting for final gate status.
Go race tests passed (93.750 s) and benchmark execution passed. The gate is now checking its declared cross-platform Go builds.
Finished: the full gate exited 0 with final line GATE GREEN using writable tool-cache paths. C99 smoke passed 384 checks; C lint and ASan/UBSan passed. The expected/found mutation failed both numeric checks with exit 1 and was fully restored. Only smoke.c has code changes; this required notes file records validation for the launcher commit.
