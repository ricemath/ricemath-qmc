Implement the batch API with scalar lane kernels and typed length errors.
Read the plan and permitted sources, then select arithmetic candidates from the public API.
Write failing bitwise comparison tests before implementation; preserve scalar errors per lane.
Update required specifications and inventories, then run focused tests and the project gate.
Selected the four original L2 discrepancy functions: arithmetic dominates and loop bounds depend only on input shape; batch lanes preserve the full scalar order. Next write fixture and length tests before implementation.
The new test failed on the missing batch API before implementation. Added scalar dispatch in chunks of at most 64, validated both lengths before writes, and kept scalar errors in caller-owned Result lanes. Focused tests now running.
Focused batch tests pass for both types, and spec/page checks pass. Updating the report generator and fresh-reference inventory so the gate validates the new Rust-only functions without changing any oracle values.
Clippy passed. Added batch report entries from existing discrepancy oracle rows and fresh-input replay of each wrapper against the same independent references. No fixture or oracle value changed. Running affected Rust tests before the full gate.
