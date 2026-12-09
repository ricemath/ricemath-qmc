KEY_TAIL: SVERIF-FIX-R4-1-REJECTED-CALL-GRIDS
TITLE: Run the rejected-call grids D3.1 to D3.3, D3.9, D3.10, D3.12 to D3.14
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D3.1, D3.2, D3.3, D3.9, D3.10, D3.12, D3.13, D3.14). No ignored test exists. Write the rejected-call matrices as direct Rust tests (error kind and field per call), not as table rows; a point that fails gets an ignored test with its finding id, and no fix. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the range_note of each of the 33 specs, When tests/sverif.rs calls each side of each range, Then the error kind and field match the spec.
2. Given dimension 0 and 1001, negative, NaN, infinite and >= 1 shifts, and bad weights, When tests/sverif.rs calls the functions, Then each returns the specified error.
3. Given the f32 overflow and the polynomial count, degree and alpha 0 and 5 cases, When tests/sverif.rs runs them, Then each gives the specified error or an f64 sum.

KEY_TAIL: SVERIF-FIX-R4-2-FRESH-1000-POINT-BOUNDS
TITLE: Check result <= fraction < next float on 1000 fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.22). No ignored test exists. Check the bound in a Rust test on 1000 fresh points per point function with exact integer arithmetic, without growing the table. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 1000 fresh points per point function and type, When tests/sverif.rs compares each with its exact fraction, Then result <= fraction < next float.
2. Given the report, When tests/sverif.rs reads D2.22, Then it is yes with the test name.
