I will make CI run the repository gate with explicit tool and target prerequisites.
I will add fast Node regression tests for missing prerequisites and workflow pins before changing the gate.
I will preserve repository-file guards, keep changes within the task files, and run the full gate.
Added Node tests first: 20 prerequisite cases failed against the original gate as expected; six pin-check cases passed. Implemented preflight, direct tool execution, CI setup, and supplied action pins; next run focused tests and inspect the diff.
All 26 Node regressions now pass in about one second; shell syntax checks pass. The full gate is running and has passed prerequisite checks, fixture/spec validation, formatting, and clippy. Preserved guards: no C files, no JavaScript files, wasm/js JavaScript presence, and capi/tests/smoke.c presence; no Excel guards exist here.
Diff whitespace checks and the real workflow pin check pass. Only two SKIPPED messages remain, both for absent repository source files; C and JavaScript file-presence guards are unchanged. Full gate has passed C/JavaScript/Python/shell lint and is running workspace tests.
