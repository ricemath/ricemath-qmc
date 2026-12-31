#include "xll_abi.h"
#include "ricemath_qmc.h"
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <winnt.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static unsigned registered[46];
static unsigned failures;
static unsigned freed;
static unsigned unregistered;
static int reject_registration;
static XCHAR module_name[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
static int same_text(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void check(int ok, const char *label) {
    if (!ok) { ++failures; (void)fprintf(stderr, "FAIL: %s\n", label); }
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module_name; return xlretSuccess; }
    if (fn == xlfUnregister && count == 1) { ++unregistered; return xlretSuccess; }
    if (fn == xlFree) { ++freed; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args[1]->val.integer == xltypeMulti) { *result = *args[0]; result->xltype |= xlbitXLFree; return xlretSuccess; }
    if (fn != xlfRegister || count < 10 || reject_registration) { return 1; }
    static const struct { const char *procedure; const char *type; const char *name; const char *help; } expected[] = {
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "QMC." #id, help},
#include "udf_list.h"
#undef UDF
    };
    for (size_t row = 0; row < sizeof(expected) / sizeof(expected[0]); ++row) {
        if (!same_text(args[1], expected[row].procedure)) { continue; }
        check(same_text(args[2], expected[row].type), "registration type");
        check(same_text(args[3], expected[row].name), "registration name");
        check(count == ((int)strlen(expected[row].type) + 8), "registration arity");
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1, "macro type");
        check(same_text(args[6], "ricemath qmc"), "category"); check(same_text(args[9], expected[row].help), "help");
        ++registered[row]; result->xltype = xltypeNum; result->val.num = (double)(row + 1); return xlretSuccess;
    }
    return 1;
}
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 *(WINAPI *Weighted)(XLOPER12 *, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Plain)(XLOPER12 *, double);
static uint64_t bits(double value) {
    uint64_t word = 0; memcpy(&word, &value, sizeof(word)); return word;
}
#define UDF(name, id, shape, help) static void test_##name(HMODULE dll);
UDF(symmetric_discrepancy_squared, SYMMETRIC_DISCREPANCY_SQUARED, plain, "")
UDF(unanchored_discrepancy_squared, UNANCHORED_DISCREPANCY_SQUARED, plain, "")
UDF(weighted_l2_star_discrepancy_squared, WEIGHTED_L2_STAR_DISCREPANCY_SQUARED, weighted, "")
UDF(weighted_centered_discrepancy_squared, WEIGHTED_CENTERED_DISCREPANCY_SQUARED, weighted, "")
#undef UDF
#define UDF(name, id, shape, help) static void test_##name(HMODULE dll) { TEST_BODY(name, id, shape) }
#define CALL_weighted(name) rm_qmc_##name(raw, 4, 2, raw, 2, &expected, NULL)
#define CALL_plain(name) rm_qmc_##name(raw, 4, 2, &expected, NULL)
#define RUN_weighted(dim) symbol.weighted(&points, dim, &weights)
#define RUN_plain(dim) symbol.plain(&points, dim)
#define TEST_BODY(name, id, shape) \
    XLOPER12 cells[4] = {{.val.num = 0.125, .xltype = xltypeNum}, {.val.num = 0.75, .xltype = xltypeNum}, \
                        {.val.num = 0.5, .xltype = xltypeNum}, {.val.num = 1.0, .xltype = xltypeNum}}; \
    XLOPER12 points = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti}; \
    XLOPER12 weights = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti}; (void)weights; \
    double raw[] = {0.125, 0.75, 0.5, 1.0}; double expected = 0; \
    union { FARPROC address; Weighted weighted; Plain plain; } symbol = {.address = GetProcAddress(dll, "xll_" #name)}; \
    check(symbol.address != NULL, "export " #name); \
    if (symbol.address != NULL) { \
        check(CALL_##shape(name) == RM_QMC_OK, "C reference"); \
        XLOPER12 *actual = RUN_##shape(2); \
        check(actual->xltype == xltypeNum && bits(actual->val.num) == bits(expected), "result bits " #id); \
        actual = RUN_##shape(0); check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "invalid dimension"); \
        actual = RUN_##shape(9007199254740994.0); check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "integer above 2^53"); \
        actual = RUN_##shape(1.5); check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "fractional dimension"); \
        points.val.array.rows = 0; actual = RUN_##shape(2); \
        check(actual->xltype == xltypeErr && actual->val.err == xlerrValue, "empty range"); points.val.array.rows = 2; \
        cells[0].val.num = -1; actual = RUN_##shape(2); \
        check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "invalid coordinate"); \
        cells[0].xltype = xltypeStr; actual = RUN_##shape(2); \
        check(actual->xltype == xltypeErr && actual->val.err == xlerrValue, "nonnumeric cell"); \
    }
UDF(symmetric_discrepancy_squared, SYMMETRIC_DISCREPANCY_SQUARED, plain, "")
UDF(unanchored_discrepancy_squared, UNANCHORED_DISCREPANCY_SQUARED, plain, "")
UDF(weighted_l2_star_discrepancy_squared, WEIGHTED_L2_STAR_DISCREPANCY_SQUARED, weighted, "")
UDF(weighted_centered_discrepancy_squared, WEIGHTED_CENTERED_DISCREPANCY_SQUARED, weighted, "")
#undef UDF
static void exercise(HMODULE dll) {
#define UDF(name, id, shape, help) test_##name(dll);
UDF(symmetric_discrepancy_squared, SYMMETRIC_DISCREPANCY_SQUARED, plain, "")
UDF(unanchored_discrepancy_squared, UNANCHORED_DISCREPANCY_SQUARED, plain, "")
UDF(weighted_l2_star_discrepancy_squared, WEIGHTED_L2_STAR_DISCREPANCY_SQUARED, weighted, "")
UDF(weighted_centered_discrepancy_squared, WEIGHTED_CENTERED_DISCREPANCY_SQUARED, weighted, "")
#undef UDF
}
typedef XLOPER12 *(WINAPI *Call_b)(double a);
typedef XLOPER12 *(WINAPI *Call_bb)(double a, double b);
typedef XLOPER12 *(WINAPI *Call_bbb)(double a, double b, double c);
typedef XLOPER12 *(WINAPI *Call_bbbb)(double a, double b, double c, double d);
typedef XLOPER12 *(WINAPI *Call_bbqb)(double a, double b, XLOPER12 *p, double c);
typedef XLOPER12 *(WINAPI *Call_bbqqb)(double a, double b, XLOPER12 *p, XLOPER12 *q, double c);
typedef XLOPER12 *(WINAPI *Call_bqbb)(double a, XLOPER12 *p, double c, double d);
typedef XLOPER12 *(WINAPI *Call_bqq)(double a, XLOPER12 *p, XLOPER12 *q);
typedef XLOPER12 *(WINAPI *Call_qb)(XLOPER12 *p, double d);
typedef XLOPER12 *(WINAPI *Call_plain)(XLOPER12 *p, double d);
typedef XLOPER12 *(WINAPI *Call_weighted)(XLOPER12 *p, double d, XLOPER12 *q);
static double floating(uint64_t word) { double value = 0; memcpy(&value, &word, sizeof(value)); return value; }
static int exact_input(uint64_t word) { return word <= UINT64_C(9007199254740992); }
static XLOPER12 *replay_0(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_radical_inverse")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_1(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_b call; } fn = {.address = GetProcAddress(dll, "xll_van_der_corput")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_2(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_b call; } fn = {.address = GetProcAddress(dll, "xll_unit_from_u64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_3(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_owen_van_der_corput")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1]); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_4(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_b call; } fn = {.address = GetProcAddress(dll, "xll_nth_prime")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } out = fn.call(9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(floating(a[0])); return out; }
static XLOPER12 *replay_5(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_b call; } fn = {.address = GetProcAddress(dll, "xll_mix64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_6(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_dimension_seed")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_7(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_owen_scramble_u64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1]); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_8(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_halton_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_9(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_scrambled_radical_inverse")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[2])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1]), (double)a[2]); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1]), (double)a[2]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_10(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_scrambled_halton_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_11(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_leaped_halton_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_12(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_owen_sobol_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_13(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_hammersley_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_14(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_halton_points")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_15(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_korobov_generator")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_16(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbqb call; } fn = {.address = GetProcAddress(dll, "xll_lattice_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t gn = an - 3; p.val.array.lparray += 3; p.val.array.columns = (int32_t)gn; for (size_t k = 0; k < gn; ++k) { if (!exact_input(a[3 + k])) { wide = 1; } p.val.array.lparray[k].val.num = (double)a[3 + k]; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], &p, floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], &p, floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_17(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbqqb call; } fn = {.address = GetProcAddress(dll, "xll_shifted_lattice_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t gn = (size_t)floating(a[3]); p.val.array.lparray += 4; p.val.array.columns = (int32_t)gn; for (size_t k = 0; k < gn; ++k) { if (!exact_input(a[4 + k])) { wide = 1; } p.val.array.lparray[k].val.num = (double)a[4 + k]; } q.val.array.lparray += 4 + gn; q.val.array.columns = (int32_t)(an - 4 - gn); if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], &p, &q, floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], &p, &q, floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_18(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_sobol_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_19(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_sobol_point_u64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_20(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_sobol_point_u64_with")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(floating(a[0]), (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_21(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_sobol_point_with")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(floating(a[0]), (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_22(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbbb call; } fn = {.address = GetProcAddress(dll, "xll_sobol_points_with")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2]), floating(a[3])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(floating(a[0]), (double)a[1], floating(a[2]), floating(a[3])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_23(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_plain call; } fn = {.address = GetProcAddress(dll, "xll_l2_star_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_24(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_plain call; } fn = {.address = GetProcAddress(dll, "xll_centered_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_25(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_plain call; } fn = {.address = GetProcAddress(dll, "xll_wrap_around_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_26(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_plain call; } fn = {.address = GetProcAddress(dll, "xll_mixture_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_27(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_plain call; } fn = {.address = GetProcAddress(dll, "xll_symmetric_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_28(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_plain call; } fn = {.address = GetProcAddress(dll, "xll_unanchored_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_29(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_weighted call; } fn = {.address = GetProcAddress(dll, "xll_weighted_l2_star_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t pn = (size_t)floating(a[1]); p.val.array.lparray += 2; p.val.array.columns = (int32_t)pn; q.val.array.lparray += 2 + pn; q.val.array.columns = (int32_t)(an - 2 - pn); out = fn.call(&p, 9007199254740994.0, &q); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0]), &q); return out; }
static XLOPER12 *replay_30(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_weighted call; } fn = {.address = GetProcAddress(dll, "xll_weighted_centered_discrepancy_squared")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t pn = (size_t)floating(a[1]); p.val.array.lparray += 2; p.val.array.columns = (int32_t)pn; q.val.array.lparray += 2 + pn; q.val.array.columns = (int32_t)(an - 2 - pn); out = fn.call(&p, 9007199254740994.0, &q); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0]), &q); return out; }
static XLOPER12 *replay_31(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_qb call; } fn = {.address = GetProcAddress(dll, "xll_star_discrepancy_1d")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_32(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; union { FARPROC address; Call_qb call; } fn = {.address = GetProcAddress(dll, "xll_star_discrepancy_2d")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 1; p.val.array.columns -= 1; out = fn.call(&p, 9007199254740994.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call(&p, floating(a[0])); return out; }
static XLOPER12 *replay_33(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bqbb call; } fn = {.address = GetProcAddress(dll, "xll_cbc_generator")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } p.val.array.lparray += 3; p.val.array.columns -= 3; if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, &p, floating(a[1]), floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], &p, floating(a[1]), floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_34(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bqq call; } fn = {.address = GetProcAddress(dll, "xll_lattice_criterion")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t gn = (size_t)floating(a[1]); p.val.array.lparray += 2; p.val.array.columns = (int32_t)gn; for (size_t k = 0; k < gn; ++k) { if (!exact_input(a[2 + k])) { wide = 1; } p.val.array.lparray[k].val.num = (double)a[2 + k]; } q.val.array.lparray += 2 + gn; q.val.array.columns = (int32_t)(an - 2 - gn); if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, &p, &q); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], &p, &q); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_35(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbqb call; } fn = {.address = GetProcAddress(dll, "xll_embedded_lattice_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t gn = an - 3; p.val.array.lparray += 3; p.val.array.columns = (int32_t)gn; for (size_t k = 0; k < gn; ++k) { if (!exact_input(a[3 + k])) { wide = 1; } p.val.array.lparray[k].val.num = (double)a[3 + k]; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1]), &p, floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1]), &p, floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_36(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bb call; } fn = {.address = GetProcAddress(dll, "xll_radical_inverse_exact")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_37(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbqb call; } fn = {.address = GetProcAddress(dll, "xll_embedded_lattice_point_u64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } size_t gn = an - 3; p.val.array.lparray += 3; p.val.array.columns = (int32_t)gn; for (size_t k = 0; k < gn; ++k) { if (!exact_input(a[3 + k])) { wide = 1; } p.val.array.lparray[k].val.num = (double)a[3 + k]; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1]), &p, floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1]), &p, floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_38(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_permuted_radical_inverse")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[2])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1]), (double)a[2]); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1]), (double)a[2]); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_39(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_permuted_halton_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_40(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_digital_shift_sobol_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_41(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_lms_sobol_point_u64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_42(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_lms_sobol_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0]) || !exact_input(a[1])) { wide = 1; } out = fn.call(9007199254740994.0, (double)a[1], floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], (double)a[1], floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_43(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_interlaced_sobol_point_u64")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1]), floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1]), floating(a[2])); if (wide) { *unavailable = 1; } return out; }
static XLOPER12 *replay_44(HMODULE dll, const uint64_t *a, size_t an, XLOPER12 *cells, int *unavailable) { XLOPER12 p = {.val.array = {cells, 1, (int32_t)an}, .xltype = xltypeMulti}; XLOPER12 q = p; (void)q; (void)a; XLOPER12 *out = NULL; int wide = 0; union { FARPROC address; Call_bbb call; } fn = {.address = GetProcAddress(dll, "xll_interlaced_sobol_point")}; if (fn.address == NULL) { *unavailable = 2; return NULL; } if (!exact_input(a[0])) { wide = 1; } out = fn.call(9007199254740994.0, floating(a[1]), floating(a[2])); check(out->xltype == xltypeErr && out->val.err == xlerrNum, "integer above 2^53"); out = fn.call((double)a[0], floating(a[1]), floating(a[2])); if (wide) { *unavailable = 1; } return out; }
typedef XLOPER12 *(*ReplayFunction)(HMODULE, const uint64_t *, size_t, XLOPER12 *, int *);
static XLOPER12 *replay_call(HMODULE dll, unsigned id, const uint64_t *a, size_t an, int *unavailable) {
    static const ReplayFunction functions[45] = {
replay_0, replay_1, replay_2, replay_3, replay_4, replay_5, replay_6, replay_7, replay_8, replay_9, replay_10, replay_11, replay_12, replay_13, replay_14, replay_15, replay_16, replay_17, replay_18, replay_19, replay_20, replay_21, replay_22, replay_23, replay_24, replay_25, replay_26, replay_27, replay_28, replay_29, replay_30, replay_31, replay_32, replay_33, replay_34, replay_35, replay_36, replay_37, replay_38, replay_39, replay_40, replay_41, replay_42, replay_43, replay_44};
    if (functions[id] == NULL) { *unavailable = 2; return NULL; }
    XLOPER12 *cells = calloc(an + 1, sizeof(XLOPER12)); if (cells == NULL) { return NULL; }
    for (size_t i = 0; i < an; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = floating(a[i]); }
    XLOPER12 *out = functions[id](dll, a, an, cells, unavailable); free(cells); return out;
}
static int replay_equal(unsigned id, const XLOPER12 *actual, const uint64_t *expected, size_t en, int status) {
    if (actual == NULL) { return 0; }
    if (status != 0) { return actual->xltype == xltypeErr && actual->val.err == (rm_qmc_error_kind(status) == RM_QMC_INVALID_INPUT ? xlerrNum : xlerrValue); }
    size_t n = 0; if (actual->xltype == xltypeNum) { n = 1; } if (actual->xltype == xltypeMulti) { n = (size_t)actual->val.array.columns; }
    if (n != en) { return 0; }
    int integers = id == 5 || id == 6 || id == 7 || id == 15 || id == 19 || id == 20 || id == 33 || id == 36 || id == 37 || id == 41 || id == 43;
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = actual->xltype == xltypeNum ? actual : &actual->val.array.lparray[i];
        double value = integers && !(id == 33 && i + 1 == n) ? (double)expected[i] : floating(expected[i]);
        if (cell->xltype != xltypeNum || bits(cell->val.num) != bits(value)) { return 0; }
    } return 1;
}
/* Native f64 wire replay. Included by the harness to use its checked ABI calls. */
static const char *const wire_names[] = {
    "radical_inverse", "van_der_corput", "unit_from_u64", "owen_van_der_corput", "nth_prime",
    "mix64", "dimension_seed", "owen_scramble_u64", "halton_point", "scrambled_radical_inverse",
    "scrambled_halton_point", "leaped_halton_point", "owen_sobol_point", "hammersley_point", "halton_points",
    "korobov_generator", "lattice_point", "shifted_lattice_point", "sobol_point", "sobol_point_u64",
    "sobol_point_u64_with", "sobol_point_with", "sobol_points_with", "l2_star_discrepancy_squared", "centered_discrepancy_squared",
    "wrap_around_discrepancy_squared", "mixture_discrepancy_squared", "symmetric_discrepancy_squared", "unanchored_discrepancy_squared", "weighted_l2_star_discrepancy_squared",
    "weighted_centered_discrepancy_squared", "star_discrepancy_1d", "star_discrepancy_2d", "cbc_generator", "lattice_criterion",
    "embedded_lattice_point", "radical_inverse_exact", "embedded_lattice_point_u64", "permuted_radical_inverse", "permuted_halton_point",
    "digital_shift_sobol_point", "lms_sobol_point_u64", "lms_sobol_point", "interlaced_sobol_point_u64", "interlaced_sobol_point",
};
static size_t words(char *text, uint64_t *out, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *end = text;
    while (*end != '\0' && n < capacity) { out[n++] = strtoull(end, &end, 16); if (*end == ',') { ++end; } else { break; } }
    return n;
}
typedef struct { unsigned rows; unsigned replayed; unsigned skipped; unsigned absent; unsigned differences; unsigned seen[45]; } ReplayCounts;
static void replay_row(HMODULE dll, char *line, uint64_t *args, uint64_t *expected, ReplayCounts *c) {
    char *fields[8] = {0}; char *cursor = line;
    for (size_t i = 0; i < 8; ++i) { if (cursor == NULL) { check(0, "wire fields"); return; } fields[i] = cursor; cursor = strchr(cursor, '\t'); if (cursor != NULL) { *cursor++ = '\0'; } }
    ++c->rows; if (strcmp(fields[0], "R") != 0) { check(0, "wire marker"); return; } if (strcmp(fields[1], "f64") != 0) { return; }
    unsigned id = (unsigned)strtoul(fields[2], NULL, 10); if (id >= 45) { check(0, "wire id"); return; }
    size_t an = words(fields[4], args, 500000); size_t en = words(fields[5], expected, 500000);
    int status = (int)strtol(fields[6], NULL, 10); int unavailable = 0;
    const XLOPER12 *actual = replay_call(dll, id, args, an, &unavailable);
    if (unavailable == 1) { ++c->skipped; return; } if (unavailable == 2) { ++c->absent; return; }
    ++c->replayed; if (status == 0) { ++c->seen[id]; }
    if (!replay_equal(id, actual, expected, en, status) && c->differences++ < 10) { (void)fprintf(stderr, "replay difference %s %s\n", wire_names[id], fields[3]); }
}
static void replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); check(file != NULL, "missing results file"); if (file == NULL) { return; }
    char *line = malloc(4000000); uint64_t *args = malloc(4000000); uint64_t *expected = malloc(4000000);
    if (line == NULL || args == NULL || expected == NULL) { check(0, "replay allocation"); free(line); free(args); free(expected); (void)fclose(file); return; }
    ReplayCounts c = {0}; unsigned end_rows = 0;
    while (fgets(line, 4000000, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end_rows = (unsigned)strtoul(line + 4, NULL, 10); break; }
        replay_row(dll, line, args, expected, &c);
    }
    check(c.rows == end_rows && c.rows > 0, "replay END count"); check(c.differences == 0, "replay bits/errors");
    for (size_t i = 0; i < 45; ++i) { check(c.seen[i] > 0, wire_names[i]); }
    (void)printf("XLL replay: %u rows, %u replayed, %u above 2^53, %u unregistered, %u differences\n", c.rows, c.replayed, c.skipped, c.absent, c.differences);
    free(expected); free(args); free(line); check(fclose(file) == 0, "close results file");
}
/* Document check. Included by the harness: compares the example of docs/excel-xll.md with the UDF results. */
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->";
typedef XLOPER12 *(WINAPI *DocsCall1)(double a);
typedef XLOPER12 *(WINAPI *DocsCall2)(double a, double b);
static void docs_format(const XLOPER12 *value, char *line, size_t size) {
    if (value->xltype == xltypeMulti && value->val.array.rows == 1 && value->val.array.columns == 1) {
        value = value->val.array.lparray;
    }
    if (value->xltype == xltypeNum) { (void)snprintf(line, size, "%.12g", value->val.num); }
    else if (value->xltype == xltypeErr && value->val.err == xlerrNum) { (void)snprintf(line, size, "#NUM!"); }
    else { (void)snprintf(line, size, "unexpected type %u", (unsigned)value->xltype); }
}
static void docs_lines(HMODULE dll, char lines[4][96]) {
    union { FARPROC address; DocsCall1 one; DocsCall2 two; } fn;
    char text[48];
    fn.address = GetProcAddress(dll, "xll_van_der_corput");
    if (fn.address != NULL) { docs_format(fn.one(5), text, sizeof(text)); (void)snprintf(lines[0], 96, "QMC.VAN_DER_CORPUT(5) = %s", text); }
    fn.address = GetProcAddress(dll, "xll_halton_point");
    if (fn.address != NULL) { docs_format(fn.two(3, 1), text, sizeof(text)); (void)snprintf(lines[1], 96, "QMC.HALTON_POINT(3, 1) = %s", text); }
    fn.address = GetProcAddress(dll, "xll_owen_van_der_corput");
    if (fn.address != NULL) { docs_format(fn.two(5, 7), text, sizeof(text)); (void)snprintf(lines[2], 96, "QMC.OWEN_VAN_DER_CORPUT(5, 7) = %s", text); }
    fn.address = GetProcAddress(dll, "xll_nth_prime");
    if (fn.address != NULL) {
        docs_format(fn.one(-1), text, sizeof(text)); (void)snprintf(lines[3], 96, "QMC.NTH_PRIME(-1) = %s", text);
    }
}
static void docs_check(HMODULE dll) {
    char lines[4][96] = {"missing", "missing", "missing", "missing"};
    docs_lines(dll, lines);
    for (size_t row = 0; row < 4; ++row) { (void)printf("%s\n", lines[row]); }
    FILE *file = fopen("docs/excel-xll.md", "rb");
    check(file != NULL, "docs/excel-xll.md exists");
    if (file == NULL) { return; }
    static char body[65536];
    size_t length = fread(body, 1, sizeof(body) - 1, file); body[length] = '\0'; (void)fclose(file);
#define UDF(name, id, shape, help) check(strstr(body, "| `QMC." #id "` |") != NULL, "document names QMC." #id);
#include "udf_list.h"
#undef UDF
    const char *at = strstr(body, docs_marker);
    check(at != NULL, "document has the example marker");
    if (at == NULL) { return; }
    at = strstr(at, "```text\n");
    check(at != NULL, "document has the example text block");
    if (at == NULL) { return; }
    at += strlen("```text\n");
    for (size_t row = 0; row < 4; ++row) {
        const char *end = strchr(at, '\n'); size_t n = end == NULL ? strlen(at) : (size_t)(end - at);
        if (n != strlen(lines[row]) || strncmp(at, lines[row], n) != 0) {
            (void)fprintf(stderr, "FAIL: document example line %u\n  document: %.*s\n  harness:  %s\n", (unsigned)(row + 1), (int)n, at, lines[row]);
            ++failures; return;
        }
        at = end == NULL ? at + n : end + 1;
    }
    check(strncmp(at, "```\n", 4) == 0, "document example ends after four lines");
}
static void test_batch_capacity(HMODULE dll) {
    union { FARPROC address; Call_bbbb call; } fn = {.address = GetProcAddress(dll, "xll_sobol_points_with")};
    check(fn.address != NULL, "sobol_points_with export"); if (fn.address == NULL) { return; }
    rm_qmc_sobol_table table; double expected[1024] = {0};
    check(rm_qmc_sobol_table_init(1, &table, NULL) == 0 && rm_qmc_sobol_points_with(&table, 0, 1024, expected, 1024, NULL) == 0, "batch C reference");
    const XLOPER12 *actual = fn.call(1, 0, 1024, 1024);
    check(actual->xltype == xltypeMulti && actual->val.array.rows == 1 && actual->val.array.columns == 1024, "batch spill above 1000");
    if (actual->xltype == xltypeMulti && actual->val.array.columns == 1024) { for (size_t i = 0; i < 1024; ++i) { check(bits(actual->val.array.lparray[i].val.num) == bits(expected[i]), "batch bits"); } }
}
int main(int argc, char **argv) {
    _Static_assert(xlFree == 0x4000 && xlCoerce == 0x4002 && xlGetName == 0x4009 && xlfRegister == 149, "Excel function numbers");
    WCHAR path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibraryW: %lu\n", GetLastError()); return 1; }
    union { FARPROC address; Lifecycle call; } open = {.address = GetProcAddress(dll, "xlAutoOpen")};
    union { FARPROC address; Lifecycle call; } close = {.address = GetProcAddress(dll, "xlAutoClose")};
    check(open.address != NULL && close.address != NULL, "lifecycle exports");
    if (open.address != NULL && close.address != NULL) {
        check(open.call() == 1, "xlAutoOpen");
        for (size_t i = 0; i < 46; ++i) { check(registered[i] == 1, "registered once"); }
        exercise(dll); test_batch_capacity(dll); docs_check(dll); replay(dll, argc > 2 ? argv[2] : "missing-results"); check(freed > 1, "Excel allocations released"); check(close.call() == 1 && unregistered == 46, "xlAutoClose unregisters all rows");
        reject_registration = 1; check(open.call() == 0, "registration failure");
    }
    check(FreeLibrary(dll) != 0, "FreeLibrary");
    (void)printf("XLL: 46 registrations and UDF bit/error checks; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
