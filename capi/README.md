# C library

The C interface of ricemath-qmc. The header is `include/ricemath_qmc.h`; the full page is
`docs/c-api.md`.

## Number types

`rm_qmc_NAME` takes and gives `double`. `rm_qmc_NAME_f32` takes and gives `float`.
`rm_qmc_NAME_ratio` takes each real number as `rm_ratio { int64_t num; int64_t den; }`.
`rm_qmc_NAME_i64` takes each real number as `int64_t`: C changes an `int64_t` to `double` with
no message, also above 2^53, so this form refuses an integer that `double` cannot hold. A
denominator 0 is an error too. An integer-valued ratio also needs to fit exactly in `double`.
The nine functions that have these forms give a rounded `double`;
the caller gives a `work` buffer with a place for each number of the lists.

```c
double work[4], out;
float single;
rm_qmc_van_der_corput(1, &out, NULL); /* 0, out 0.5 */
rm_qmc_van_der_corput_f32(1, &single, NULL); /* 0, single 0.5 */
rm_ratio half[1] = {{1, 2}};
rm_qmc_l2_star_discrepancy_squared_ratio(half, 1, 1, work, 4, &out, NULL); /* 0, out 0.083333333333333315 */
int64_t zero[1] = {0};
rm_qmc_l2_star_discrepancy_squared_i64(zero, 1, 1, work, 4, &out, NULL); /* 0, out 0.33333333333333331 */
```

The other functions have no such form; `docs/number-forms.tsv` gives the reason for each.
