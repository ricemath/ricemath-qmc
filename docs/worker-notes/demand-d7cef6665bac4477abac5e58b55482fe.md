I will inspect the merged WebAssembly work against the assigned packet and repository rules.
I will preserve the existing plan and make only authorized implementation, documentation, and test fixes.
I will run native WebAssembly tests, the target build when available, and the declared project gate.
The launcher owns git writes; all changes will remain on disk for its snapshots.
The merged tree already implements all 21 calls; native tests and the full gate are running to expose concrete gaps before edits.
All five native WebAssembly tests pass, including both precisions and all 21 calls. The release WebAssembly build fails because wasm32-unknown-unknown is not installed; no network installation is authorized.
Added a native ABI regression test for both public precision exports: malformed counts, short split slices, unknown IDs, empty results, and successful recovery with cleared details.
All six focused tests pass in 0.01 seconds and WebAssembly clippy passes with warnings denied. The gate is still running the existing workspace tests; no production-code defect has surfaced.
The final regression test and clippy rerun pass; formatting and whitespace checks pass. The gate is awaiting the existing CBC oracle replay; all implementation files remain unchanged apart from the added ABI test.
The existing CBC replay passed in 96 seconds; the gate has continued through discrepancy, point, documentation-example, and Sobol tests without failure. Waiting for the remaining gate stages.
The first workspace pass has completed core tests and C unit/detail checks; C fixture replay is now running. No required C export is missing for this row, so no C/header/docs regeneration is needed.
- 2026-12-04T14:01:27Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_fraction_value.rs, docs/go.md, docs/mutants/capi-1-fraction-value.md, docs/worker-notes/demand-2abbf657aa664e6cbf215c8055b69776.md, docs/worker-notes/demand-d7cef6665bac4477abac5e58b55482fe.md, go/cgo/doc.go, go/cgo/qmccgo.go, go/cgo/qmccgo_test.go, wasm/src/lib.rs.
The full gate remains active in fixture/test validation; waiting for its result without changing the implementation or protected paths.
The full gate remains active in fixture/test validation; waiting for its result without changing the implementation or protected paths.
The full gate remains active in fixture/test validation; waiting for its result without changing the implementation or protected paths.
The full gate remains active in fixture/test validation; waiting for its result without changing the implementation or protected paths.
The full gate remains active in fixture/test validation; waiting for its result without changing the implementation or protected paths.
The full gate remains active in fixture/test validation; waiting for its result without changing the implementation or protected paths.
The first gate passed Rust/std/no_std/doc checks and 442 C smoke checks, then failed because staticcheck's default cache is read-only. Rerunning with XDG_CACHE_HOME in ignored target/cache; no source or gate change is needed.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
The gate rerun is active with its cache directed to target/cache; waiting for validation while preserving the completed implementation and ABI regression test.
Finished: XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh exited 0 with final line GATE GREEN; Go race tests, lints, cross-builds, and C examples passed. All six native WASM tests pass. Only target-build/import-list/size verification remains unavailable because wasm32-unknown-unknown is not installed. No production-code, fixture, or pinned-API behavior changes were required.
