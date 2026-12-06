I will inspect the fraction conversion and text-copy helpers under the repository rules.
I will check whether the two listed OR-to-XOR mutants are observable or equivalent.
I will add focused tests where useful, document the findings, and run the project gate.
Production code and generated fixtures will remain unchanged.
The two fraction mutations are equivalent because their operands have disjoint bit ranges; the text-copy division mutation has no loop limit. Added an exported fraction regression test and equivalence report; the full mutation run is underway.
The new regression compares 576 C calls with core fractions; focused compilation is running, and formatting is being checked.
Focused C regression passed in 0.00 seconds and rustfmt passed; waiting for mutation results before the required repeat and gate.
Clippy passed with warnings denied. Workspace tests are running while the first mutation baseline is still in progress; no production edits were needed.
Workspace compilation completed and tests are progressing; the full mutation baseline has not emitted a result yet. The equivalence proof covers every possible u64 limb input.
