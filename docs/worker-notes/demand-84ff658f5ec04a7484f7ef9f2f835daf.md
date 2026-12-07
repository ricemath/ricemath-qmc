# demand-84ff658f notes

Plan: add include list to Cargo.toml, new gate step "crates.io package: file list and size",
release.yml with trusted publishing, mjs tests, checklist section; prove packed crate tests pass in a copy.
Why: owner request, crate goes to crates.io with only crate files.
- 2026-12-07T20:06:31Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md.
- 2026-12-07T20:07:31Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md.
- packed copy: cargo package and cargo test pass; gate step written; next: run step, release.yml, mjs tests
- checklist written; next: run full gate
- 2026-12-07T20:09:32Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:10:32Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:11:33Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:12:33Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:13:34Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:14:34Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:15:35Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:16:36Z launcher: no commit for 60 s; 694 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:17:36Z launcher: no commit for 60 s; 755 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- full gate running (over 10 min); about 5 min of budget left
- last: all work written; new gate step passes in the gate run (85 files, 1965519 bytes); node tests 45/45; full gate past Go steps, still running at stop
- 2026-12-07T20:20:07Z launcher: no commit for 60 s; 906 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, tools/gate.sh.
- 2026-12-07T20:22:09Z launcher: no commit for 60 s; 1027 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-84ff658f5ec04a7484f7ef9f2f835daf.md, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/_lib/libricemath_qmc_capi.so, tools/gate.sh.
- full gate finished: last line GATE GREEN
