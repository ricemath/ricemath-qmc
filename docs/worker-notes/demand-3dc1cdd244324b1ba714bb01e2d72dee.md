I will inspect the NuGet workflow and existing workflow checks.
I will add dependency fetching before package scripts that invoke offline Cargo.
I will extend the focused workflow check and run it, without running the full gate.
I added the same pinned Rust toolchain used by the build job and a locked fetch before package replay.
I added a regression check that fails when a workflow job invokes offline Cargo without an earlier locked fetch.
The focused Node workflow suite and pinned-action workflow check pass; I am reviewing the final diff now.
I applied the fetch-order check to every workflow file, and the NuGet test also proves removal of its fetch fails.
The final focused suite passes 79 tests; workflow pin validation and diff whitespace checks pass.
The full gate remains for factory verification because this session explicitly forbids running it.
The first all-workflow check exposed Maven fetching inside the same multiline run step; I updated the check to preserve command order.
The corrected workflow suite passes all 79 tests, and the standalone workflow check and diff check pass.
Final: NuGet package job now fetches locked dependencies before pack.sh; the factory will run the full gate.
