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
#include <string.h>
static unsigned registered[4];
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
    if (fn != xlfRegister || count < 11 || reject_registration) { return 1; }
    static const struct { const char *procedure; const char *type; const char *name; const char *help; } expected[] = {
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "QMC." #id, help},
#include "udf_list.h"
#undef UDF
    };
    for (size_t row = 0; row < sizeof(expected) / sizeof(expected[0]); ++row) {
        if (!same_text(args[1], expected[row].procedure)) { continue; }
        check(same_text(args[2], expected[row].type), "registration type");
        check(same_text(args[3], expected[row].name), "registration name");
        check(count == (strcmp(expected[row].type, TYPE_weighted) == 0 ? 13 : 12), "registration arity");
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
#include "udf_list.h"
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
#include "udf_list.h"
#undef UDF
static void exercise(HMODULE dll) {
#define UDF(name, id, shape, help) test_##name(dll);
#include "udf_list.h"
#undef UDF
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
        for (size_t i = 0; i < 4; ++i) { check(registered[i] == 1, "registered once"); }
        exercise(dll); check(freed > 1, "Excel allocations released"); check(close.call() == 1 && unregistered == 4, "xlAutoClose unregisters all rows");
        reject_registration = 1; check(open.call() == 0, "registration failure");
    }
    check(FreeLibrary(dll) != 0, "FreeLibrary");
    (void)printf("XLL: 4 registrations and UDF bit/error checks; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
