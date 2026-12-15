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
static XLOPER12 registrations[4];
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
typedef int32_t (*PlainCore)(const double *, size_t, size_t, double *, rm_qmc_error_detail *);
typedef int32_t (*WeightedCore)(const double *, size_t, size_t, const double *, size_t, double *, rm_qmc_error_detail *);
static XLOPER12 *calculate(XLOPER12 *points, double dim, XLOPER12 *weights, PlainCore plain, WeightedCore weighted) {
    if (!(dim >= 1 && dim <= 9007199254740992.0) || floor(dim) != dim) { return error_result(xlerrNum); }
    double *p = NULL;
    double *w = NULL;
    double output = 0;
    size_t pn = 0;
    size_t wn = 0;
    int32_t status = RM_QMC_OK;
    int ok = read_slice(points, &p, &pn);
    if (ok && weighted != NULL) { ok = read_slice(weights, &w, &wn); }
    if (ok) {
        status = weighted != NULL ? weighted(p, pn, (size_t)dim, w, wn, &output, NULL) : plain(p, pn, (size_t)dim, &output, NULL);
    }
    free(w); free(p);
    if (!ok) { return error_result(xlerrValue); }
    if (status != RM_QMC_OK) { return error_result(rm_qmc_error_kind(status) == RM_QMC_INVALID_INPUT ? xlerrNum : xlerrValue); }
    result.xltype = xltypeNum; result.val.num = output; return &result;
}
#define DEFINE_weighted(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d, XLOPER12 *w); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d, XLOPER12 *w) { return calculate(p, d, w, NULL, rm_qmc_##name); }
#define DEFINE_plain(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d); \
    XLOPER12 *WINAPI xll_##name(XLOPER12 *p, double d) { return calculate(p, d, NULL, rm_qmc_##name, NULL); }
#define UDF(name, id, shape, help) DEFINE_##shape(name)
#include "udf_list.h"
#undef UDF
static int register_one(XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *help) {
    const char *texts[] = {procedure, type, name, (strcmp(type, TYPE_weighted) == 0 ? "points,dim,weights" : "points,dim"), "", "ricemath qmc", "", "", help,
                          "Row-major points in [0,1] (dimensionless)", "Positive integer dimension", "Nonnegative weights (dimensionless)"};
    XCHAR storage[12][256] = {{0}};
    XLOPER12 values[12] = {0};
    XLOPER12 *args[13] = {module};
    for (size_t i = 0; i < 12; ++i) {
        size_t n = strlen(texts[i]);
        if (n > 255) { return 0; }
        storage[i][0] = (XCHAR)n;
        for (size_t j = 0; j < n; ++j) { storage[i][j + 1] = (unsigned char)texts[i][j]; }
        values[i].xltype = xltypeStr; values[i].val.str = storage[i]; args[i + 1] = &values[i];
    }
    args[5]->xltype = xltypeNum; args[5]->val.num = 1;
    if (registration_count >= 4) { return 0; }
    XLOPER12 *id = &registrations[registration_count];
    if (callback(xlfRegister, strcmp(type, TYPE_weighted) == 0 ? 13 : 12, args, id) != xlretSuccess || id->xltype != xltypeNum) { return 0; }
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
