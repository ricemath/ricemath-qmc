I will inspect the declared base and current worktree for the bibliography test and platform support.
I will check whether the review finding points to missing non-test implementation.
I will make scoped corrections, preserving existing working behavior.
I will run focused checks only because the session forbids the full gate.
Focused `cargo test --offline --locked --test bibliography -- --nocapture` passed (14 tests, 0.32 s).
Verified release-ci already tests native Windows, Alpine/musl and five QEMU targets; package manifest excludes the bibliography test.
`cargo package --offline` could not resolve local crate version ricemath-core 0.1.3 from the offline index; no source issue indicated.
No additional code change is warranted because the point and platform matrix are already correct at the declared base.
Final review complete; leaving only this required run record and reporting the focused evidence plus package limitation.
