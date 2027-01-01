# Language coverage

Each language package of this library gives the same functions as the C header. When a package
has no function of the header, or has it under a different name, this page tells you why. The
list `tools/language_gaps.txt` has the functions that are not written yet. The gate checks the
header against each language folder, and it checks the header against the names in the compiled
C library.

| language | function | reason |
| --- | --- | --- |
| ada | `*_discrepancy_squared` | the name is `L2_Star_Squared`, `Centered_Squared`, `Weighted_L2_Star_Squared`, `Weighted_Centered_Squared`, `Symmetric_Squared`, `Unanchored_Squared`, `Wrap_Around_Squared` or `Mixture_Squared`, in the generic packages `Generic_Discrepancy` and `Generic_Discrepancy_Periodic` |
| ada | `sobol_table_init` | the name is `New_Table` in the generic package `Generic_Sobol`; it returns a `Table_Result` |
| ada | `star_discrepancy_1d` | the name is `Star_1D` in the generic package `Generic_Discrepancy` |
| excel | `sobol_table_init` | a `Sobol_Table` is a C struct that a cell cannot hold, and Office.js custom functions pass no handle between cells; each `SOBOL_*_WITH` function builds the table inside its own call |
| wasm | `*_i64` | the form `nameRatio` takes a `bigint` or `{ num, den }` for each real number, so it holds the `_i64` form: a `bigint` that a 64-bit float cannot hold is refused |
