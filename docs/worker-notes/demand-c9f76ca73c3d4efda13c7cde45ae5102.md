I will inspect the fraction-value helpers and the repository validation rules.
I will classify the two reported mutations using exported behavior or direct helper tests.
I will add only the authorized tests and mutation report, then run focused tests and the gate.
Both OR-to-XOR mutations are equivalent because the u64 halves occupy disjoint bits; copy_text division can loop forever. Initial mutation run needed the absent target parent directory; created it and added boundary tests and the report.
Added three C-facing tests for radix-power boundaries, exact error details, and all kind-name exports. Focused tests, the full 74-mutant audit, and the gate are running; production code is unchanged.
Focused tests passed: three tests, 0.00 seconds. Gate passed fixture integrity and specification checks and reached formatting; mutation audit has enumerated 74 cases.
