Will inspect the five named test files and their dead_code expectations.
Will preserve fixture replay behavior and arithmetic while removing the lint causes.
Will lower only the matching lint baseline entries and run focused tests plus tools/gate.sh.
Confirmed all five sites suppress unused shared helpers; removed expectations first to expose compiler diagnostics before applying the existing compile-time reference pattern.
Applied compile-time helper references and removed all five baseline entries; focused compilation exposed redundant Error qualification, now corrected; gate is running.
All 31 focused tests passed; workspace Clippy with -D warnings and lint checker pass with zero baseline exceptions. Full gate is progressing after the corrected unused-helper references.
