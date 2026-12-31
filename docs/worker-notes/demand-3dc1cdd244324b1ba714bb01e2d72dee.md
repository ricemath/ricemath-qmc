I will inspect the NuGet workflow and existing workflow checks.
I will add dependency fetching before package scripts that invoke offline Cargo.
I will extend the focused workflow check and run it, without running the full gate.
I added the same pinned Rust toolchain used by the build job and a locked fetch before package replay.
I added a regression check that fails when a workflow job invokes offline Cargo without an earlier locked fetch.
The focused Node workflow suite and pinned-action workflow check pass; I am reviewing the final diff now.
