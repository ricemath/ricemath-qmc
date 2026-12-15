#include "xll_abi.h"
#include "ricemath_qmc.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
#define UDF(name, id, shape, help)
#include "udf_list.h"
#undef UDF
static XLOPER12 registrations[43];
static size_t registration_count;
static XLOPER12 *error_result(int error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static void release(XLOPER12 *value) {
    XLOPER12 *args[] = {value};
    (void)callback(xlFree, 1, args, NULL);
}
static int copy_multi(const XLOPER12 *value, double **data, size_t *length) {
    if ((value->xltype & ~(uint32_t)xlbitXLFree) != xltypeMulti || value->val.array.rows <= 0 || value->val.array.columns <= 0) { return 0; }
    size_t rows = (size_t)value->val.array.rows;
    size_t columns = (size_t)value->val.array.columns;
    if (rows > SIZE_MAX / columns || rows * columns > SIZE_MAX / sizeof(double) || value->val.array.lparray == NULL) { return 0; }
    *length = rows * columns; *data = malloc(*length * sizeof(double));
    if (*data == NULL) { return 0; }
    for (size_t i = 0; i < *length; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum && cell->xltype != xltypeInt) { return 0; }
        (*data)[i] = cell->xltype == xltypeNum ? cell->val.num : (double)cell->val.integer;
    }
    return 1;
}
static int read_slice(XLOPER12 *input, double **data, size_t *length) {
    XLOPER12 converted = {0};
    XLOPER12 type = {.val.integer = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &converted) != xlretSuccess) { return 0; }
    int ok = copy_multi(&converted, data, length);
    release(&converted); return ok;
}
/* Scalar integers are limited to Excel's exact integer range. Table arguments
 * specify the dimension of a C-initialized table; outputs are caller-sized rows.
 * Integer outputs (including fraction limbs) use Excel numeric conversion. */
static int integer(double x) { return x >= 0 && x <= 9007199254740992.0 && floor(x) == x; }
static _Thread_local XLOPER12 cells[1001];
typedef struct { uint64_t a, b, c, d; double *p, *q; size_t pn, qn; } Request;
static XLOPER12 *finish_call(int32_t status, const double *out, const uint64_t *u, size_t n, int integers) {
    if (status != 0) { return error_result(rm_qmc_error_kind(status) == RM_QMC_INVALID_INPUT ? xlerrNum : xlerrValue); }
    if (n == 1) { result.xltype = xltypeNum; result.val.num = integers ? (double)u[0] : out[0]; return &result; }
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = integers == 2 && i + 1 == n ? out[0] : (integers ? (double)u[i] : out[i]); }
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
typedef int32_t (*Core)(Request *, double *, uint64_t *, size_t *, int *);
static XLOPER12 *invoke(Core core, double a, double b, double c, double d, XLOPER12 *p, XLOPER12 *q) {
    if (!integer(a) || !integer(b) || !integer(c) || !integer(d)) { return error_result(xlerrNum); }
    Request r = {.a = (uint64_t)a, .b = (uint64_t)b, .c = (uint64_t)c, .d = (uint64_t)d};
    int ok = (p == NULL || read_slice(p, &r.p, &r.pn)) && (q == NULL || read_slice(q, &r.q, &r.qn));
    double out[1001] = {0}; uint64_t u[1001] = {0}; size_t n = 1; int integers = 0;
    int32_t status = ok ? core(&r, out, u, &n, &integers) : RM_QMC_NULL_POINTER;
    free(r.q); free(r.p); return finish_call(status, out, u, n, integers);
}
static int generator(const Request *r, uint64_t *g) {
    if (r->pn > 1000) { return 0; }
    for (size_t i = 0; i < r->pn; ++i) { if (!integer(r->p[i])) { return 0; } g[i] = (uint64_t)r->p[i]; } return 1;
}
static int32_t core_radical_inverse(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } return rm_qmc_radical_inverse(r->a, (uint32_t)r->b, o, NULL); }
static int32_t core_van_der_corput(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_van_der_corput(r->a, o, NULL); }
static int32_t core_unit_from_u64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_unit_from_u64(r->a, o, NULL); }
static int32_t core_owen_van_der_corput(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_owen_van_der_corput(r->a, r->b, o, NULL); }
static int32_t core_nth_prime(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; uint32_t prime = 0; int32_t s = rm_qmc_nth_prime((size_t)r->a, &prime, NULL); o[0] = prime; return s; }
static int32_t core_mix64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *t = 1; return rm_qmc_mix64(r->a, u, NULL); }
static int32_t core_dimension_seed(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *t = 1; return rm_qmc_dimension_seed(r->a, r->b, u, NULL); }
static int32_t core_owen_scramble_u64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *t = 1; return rm_qmc_owen_scramble_u64(r->a, r->b, u, NULL); }
static int32_t core_halton_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->b; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_halton_point(r->a, o, *n, NULL); }
static int32_t core_scrambled_radical_inverse(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } return rm_qmc_scrambled_radical_inverse(r->a, (uint32_t)r->b, r->c, o, NULL); }
static int32_t core_scrambled_halton_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_scrambled_halton_point(r->a, r->b, o, *n, NULL); }
static int32_t core_leaped_halton_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_leaped_halton_point(r->a, r->b, o, *n, NULL); }
static int32_t core_owen_sobol_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_owen_sobol_point(r->a, r->b, o, *n, NULL); }
static int32_t core_korobov_generator(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } *t = 1; return rm_qmc_korobov_generator(r->a, r->b, u, *n, NULL); }
static int32_t core_lattice_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; uint64_t g[1000]; if (!generator(r, g)) { return RM_QMC_INVALID_INPUT; } *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_lattice_point(r->a, r->b, g, r->pn, o, *n, NULL); }
static int32_t core_shifted_lattice_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; uint64_t g[1000]; if (!generator(r, g)) { return RM_QMC_INVALID_INPUT; } *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_shifted_lattice_point(r->a, r->b, g, r->pn, r->q, r->qn, o, *n, NULL); }
static int32_t core_sobol_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->b; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_sobol_point(r->a, o, *n, NULL); }
static int32_t core_sobol_point_u64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->b; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } *t = 1; return rm_qmc_sobol_point_u64(r->a, u, *n, NULL); }
static int32_t core_sobol_point_u64_with(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; rm_qmc_sobol_table table; int32_t s = rm_qmc_sobol_table_init((size_t)r->a, &table, NULL); if (s != 0) { return s; } *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } *t = 1; return rm_qmc_sobol_point_u64_with(&table, r->b, u, *n, NULL); }
static int32_t core_sobol_point_with(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; rm_qmc_sobol_table table; int32_t s = rm_qmc_sobol_table_init((size_t)r->a, &table, NULL); if (s != 0) { return s; } *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_sobol_point_with(&table, r->b, o, *n, NULL); }
static int32_t core_sobol_points_with(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; rm_qmc_sobol_table table; int32_t s = rm_qmc_sobol_table_init((size_t)r->a, &table, NULL); if (s != 0) { return s; } *n = (size_t)r->d; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_sobol_points_with(&table, r->b, (size_t)r->c, o, *n, NULL); }
static int32_t core_l2_star_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_l2_star_discrepancy_squared(r->p, r->pn, (size_t)r->d, o, NULL); }
static int32_t core_centered_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_centered_discrepancy_squared(r->p, r->pn, (size_t)r->d, o, NULL); }
static int32_t core_wrap_around_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_wrap_around_discrepancy_squared(r->p, r->pn, (size_t)r->d, o, NULL); }
static int32_t core_mixture_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_mixture_discrepancy_squared(r->p, r->pn, (size_t)r->d, o, NULL); }
static int32_t core_symmetric_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_symmetric_discrepancy_squared(r->p, r->pn, (size_t)r->d, o, NULL); }
static int32_t core_unanchored_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_unanchored_discrepancy_squared(r->p, r->pn, (size_t)r->d, o, NULL); }
static int32_t core_weighted_l2_star_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_weighted_l2_star_discrepancy_squared(r->p, r->pn, (size_t)r->d, r->q, r->qn, o, NULL); }
static int32_t core_weighted_centered_discrepancy_squared(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; return rm_qmc_weighted_centered_discrepancy_squared(r->p, r->pn, (size_t)r->d, r->q, r->qn, o, NULL); }
static int32_t core_star_discrepancy_1d(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; if (r->d > 1000000) { return RM_QMC_INVALID_INPUT; } double *w = calloc((size_t)r->d + 1, sizeof(double)); if (w == NULL) { return RM_QMC_NULL_POINTER; } int32_t s = rm_qmc_star_discrepancy_1d(r->p, r->pn, w, (size_t)r->d, o, NULL); free(w); return s; }
static int32_t core_star_discrepancy_2d(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; if (r->d > 1000000) { return RM_QMC_INVALID_INPUT; } double *w = calloc((size_t)r->d + 1, sizeof(double)); if (w == NULL) { return RM_QMC_NULL_POINTER; } int32_t s = rm_qmc_star_discrepancy_2d(r->p, r->pn, w, (size_t)r->d, o, NULL); free(w); return s; }
static int32_t core_cbc_generator(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; *t = 1; if (*n > 1000 || r->d > 1000000) { return RM_QMC_INVALID_INPUT; } double *w = calloc((size_t)r->d + 1, sizeof(double)); if (w == NULL) { return RM_QMC_NULL_POINTER; } double score = 0; int32_t s = rm_qmc_cbc_generator(r->a, r->p, r->pn, u, *n, w, (size_t)r->d, &score, NULL); free(w); o[0] = score; ++*n; *t = 2; return s; }
static int32_t core_lattice_criterion(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; uint64_t g[1000]; if (!generator(r, g)) { return RM_QMC_INVALID_INPUT; } return rm_qmc_lattice_criterion(r->a, g, r->pn, r->q, r->qn, o, NULL); }
static int32_t core_embedded_lattice_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; uint64_t g[1000]; if (!generator(r, g)) { return RM_QMC_INVALID_INPUT; } *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } return rm_qmc_embedded_lattice_point(r->a, (uint32_t)r->b, g, r->pn, o, *n, NULL); }
static int32_t core_radical_inverse_exact(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } rm_qmc_fraction f = {0}; *n = 4; *t = 1; int32_t s = rm_qmc_radical_inverse_exact(r->a, (uint32_t)r->b, &f, NULL); u[0] = f.num_lo; u[1] = f.num_hi; u[2] = f.den_lo; u[3] = f.den_hi; return s; }
static int32_t core_embedded_lattice_point_u64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; uint64_t g[1000]; if (!generator(r, g)) { return RM_QMC_INVALID_INPUT; } *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } *t = 1; return rm_qmc_embedded_lattice_point_u64(r->a, (uint32_t)r->b, g, r->pn, u, *n, NULL); }
static int32_t core_permuted_radical_inverse(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } return rm_qmc_permuted_radical_inverse(r->a, (uint32_t)r->b, r->c, o, NULL); }
static int32_t core_permuted_halton_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_permuted_halton_point(r->a, r->b, o, *n, NULL); }
static int32_t core_digital_shift_sobol_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_digital_shift_sobol_point(r->a, r->b, o, *n, NULL); }
static int32_t core_lms_sobol_point_u64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } *t = 1; return rm_qmc_lms_sobol_point_u64(r->a, r->b, u, *n, NULL); }
static int32_t core_lms_sobol_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } return rm_qmc_lms_sobol_point(r->a, r->b, o, *n, NULL); }
static int32_t core_interlaced_sobol_point_u64(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } *t = 1; if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } return rm_qmc_interlaced_sobol_point_u64(r->a, (uint32_t)r->b, u, *n, NULL); }
static int32_t core_interlaced_sobol_point(Request *r, double *o, uint64_t *u, size_t *n, int *t) { (void)r; (void)o; (void)u; (void)n; (void)t; *n = (size_t)r->c; if (*n > 1000) { return RM_QMC_INVALID_INPUT; } if (r->b > UINT32_MAX) { return RM_QMC_INVALID_INPUT; } return rm_qmc_interlaced_sobol_point(r->a, (uint32_t)r->b, o, *n, NULL); }
#define DEFINE_b(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a); \
    XLOPER12 *WINAPI xll_##name(double a) { return invoke(core_##name, a, 0, 0, 0, NULL, NULL); }
#define DEFINE_bb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b); \
    XLOPER12 *WINAPI xll_##name(double a, double b) { return invoke(core_##name, a, b, 0, 0, NULL, NULL); }
#define DEFINE_bbb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
    XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return invoke(core_##name, a, b, c, 0, NULL, NULL); }
#define DEFINE_bbbb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); \
    XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return invoke(core_##name, a, b, c, d, NULL, NULL); }
#define DEFINE_bbqb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, XLOPER12 *p, double c); \
    XLOPER12 *WINAPI xll_##name(double a, double b, XLOPER12 *p, double c) { return invoke(core_##name, a, b, c, 0, p, NULL); }
#define DEFINE_bbqqb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, XLOPER12 *p, XLOPER12 *q, double c); \
    XLOPER12 *WINAPI xll_##name(double a, double b, XLOPER12 *p, XLOPER12 *q, double c) { return invoke(core_##name, a, b, c, 0, p, q); }
#define DEFINE_bqbb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *p, double c, double d); \
    XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *p, double c, double d) { return invoke(core_##name, a, 0, c, d, p, NULL); }
#define DEFINE_bqq(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *p, XLOPER12 *q); \
    XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *p, XLOPER12 *q) { return invoke(core_##name, a, 0, 0, 0, p, q); }
#define DEFINE_qb(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d) { return invoke(core_##name, 0, 0, 0, d, p, NULL); }
#define DEFINE_plain(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d) { return invoke(core_##name, 0, 0, 0, d, p, NULL); }
#define DEFINE_weighted(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d, XLOPER12 *q); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d, XLOPER12 *q) { return invoke(core_##name, 0, 0, 0, d, p, q); }
#define UDF(name, id, shape, help) DEFINE_##shape(name)
#include "udf_list.h"
#undef UDF
static int register_one(XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *help) {
    const char *texts[] = {procedure, type, name, "a,b,c,d,e", "", "ricemath qmc", "", "", help,
                          "Row-major points in [0,1] (dimensionless)", "Positive integer dimension", "Nonnegative weights (dimensionless)", "Integer size", "Integer size"};
    XCHAR storage[14][256] = {{0}};
    XLOPER12 values[14] = {0};
    XLOPER12 *args[15] = {module};
    for (size_t i = 0; i < 14; ++i) {
        size_t n = strlen(texts[i]);
        if (n > 255) { return 0; }
        storage[i][0] = (XCHAR)n;
        for (size_t j = 0; j < n; ++j) { storage[i][j + 1] = (unsigned char)texts[i][j]; }
        values[i].xltype = xltypeStr; values[i].val.str = storage[i]; args[i + 1] = &values[i];
    }
    args[5]->xltype = xltypeNum; args[5]->val.num = 1;
    if (registration_count >= 43) { return 0; }
    XLOPER12 *id = &registrations[registration_count];
    if (callback(xlfRegister, (int)strlen(type) + 8, args, id) != xlretSuccess || id->xltype != xltypeNum) { return 0; }
    ++registration_count; return 1;
}
int WINAPI xlAutoClose(void) {
    while (registration_count > 0) {
        XLOPER12 *args[] = {&registrations[--registration_count]};
        XLOPER12 ignored = {0};
        (void)callback(xlfUnregister, 1, args, &ignored);
    }
    return 1;
}
int WINAPI xlAutoOpen(void) {
    union { FARPROC address; ExcelCallback call; } entry = {.address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")};
    callback = entry.call;
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) if (ok) { ok = register_one(&module, "xll_" #name, TYPE_##shape, "QMC." #id, help); }
#include "udf_list.h"
#undef UDF
    release(&module);
    if (!ok) { (void)xlAutoClose(); }
    return ok;
}
void WINAPI xlAutoFree12(XLOPER12 *value) { (void)value; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {12, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'q', 'm', 'c'};
    if (action == NULL || !((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.integer == 1))) { return error_result(xlerrValue); }
    result.xltype = xltypeStr; result.val.str = name; return &result;
}
