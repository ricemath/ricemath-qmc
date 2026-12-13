I will inspect the fraction-value helpers and the repository validation rules.
I will classify the two reported mutations using exported behavior or direct helper tests.
I will add only the authorized tests and mutation report, then run focused tests and the gate.
Both OR-to-XOR mutations are equivalent because the u64 halves occupy disjoint bits; copy_text division can loop forever. Initial mutation run needed the absent target parent directory; created it and added boundary tests and the report.
Added three C-facing tests for radix-power boundaries, exact error details, and all kind-name exports. Focused tests, the full 74-mutant audit, and the gate are running; production code is unchanged.
Focused tests passed: three tests, 0.00 seconds. Gate passed fixture integrity and specification checks and reached formatting; mutation audit has enumerated 74 cases.
- 2026-12-13T19:44:41Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
Validation is still running after the focused pass; no production changes or additional source changes are required.
Clippy with warnings as errors passed, as did the repository lint baseline checks. The gate and full mutation audit continue; the focused tests remain green.
- 2026-12-13T19:47:15Z launcher: no commit for 60 s; 398 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
The full mutation baseline passed (104 seconds build, 67 seconds test); its automatic timeout is 340 seconds. The gate has reached C lint and release compilation.
- 2026-12-13T19:49:10Z launcher: no commit for 64 s; 512 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T19:50:16Z launcher: no commit for 62 s; 579 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
C, JavaScript, Python and shell lint checks passed. The gate is compiling workspace tests; the full mutation run is testing altered programs after its successful baseline.
- 2026-12-13T19:52:29Z launcher: no commit for 65 s; 712 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T19:53:34Z launcher: no commit for 60 s; 776 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
First full mutation run finished: 74 tested in eight minutes, one caught and 73 unviable, so it provides no distinguishing evidence for the equivalent joins. Started the required exact repeat; workspace gate still running.
- 2026-12-13T19:55:51Z launcher: no commit for 63 s; 913 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T19:56:57Z launcher: no commit for 60 s; 980 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
Read structured mutation outcomes, not logfiles. Repeat baseline passed (36 seconds build, 25 seconds test), and its first two viable mutants were caught; recorded the first run limitation in the report.
- 2026-12-13T19:58:40Z launcher: no commit for 60 s; 1083 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T19:59:48Z launcher: no commit for 63 s; 1151 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T20:01:00Z launcher: no commit for 63 s; 1223 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
Repeat reproduced both specified fraction XOR survivors and the copy_text division timeout (127 seconds). Both survivors are documented as equivalent; the timeout loop analysis matches the observed nontermination.
- 2026-12-13T20:03:16Z launcher: no commit for 64 s; 1359 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T20:04:22Z launcher: no commit for 60 s; 1424 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
- 2026-12-13T20:05:28Z launcher: no commit for 60 s; 1491 s elapsed. Files changed so far: capi/tests/mutants_13_fraction_value.rs, docs/mutants/capi-13-fraction-value.md, docs/worker-notes/demand-c9f76ca73c3d4efda13c7cde45ae5102.md.
