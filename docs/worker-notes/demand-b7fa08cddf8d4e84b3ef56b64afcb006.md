Plan: handle the 2 fraction_value `|` to `^` mutants and the copy_text timeout of QMC-CAPI-MUTANTS-11.
The operands of each `|` have no common bits, so both look equivalent; confirm with cargo-mutants.
Then write docs/mutants/capi-11-fraction-value.md and run the gate.
