/* C ABI gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_qmc.h"
typedef struct {
    const char *name;
    int argc;
    mxClassID type;
    uint64_t limits[3];
    int32_t (*call)(const uint64_t *, int, void *, rm_qmc_error_detail *);
} Binding;
typedef struct {
    const char *name;
    int argc;
    int32_t (*call)(const mxArray *const *, int, mxArray **, rm_qmc_error_detail *);
} ArrayBinding;
static void invalid(const char *text) {
    mexErrMsgIdAndTxt("ricemath:qmc:invalid_input", "%s", text);
}
static uint64_t integer_at(const mxArray *a, mwIndex i, uint64_t limit) {
    uint64_t result = 0;
    if (mxIsUint64(a)) {
        result = ((const uint64_t *)mxGetData(a))[i];
    } else if (mxIsInt64(a)) {
        const int64_t value = ((const int64_t *)mxGetData(a))[i];
        if (value < 0) { invalid("Expected a nonnegative integer"); }
        result = (uint64_t)value;
    } else {
        double value = 0;
        switch (mxGetClassID(a)) {
#define READ_VALUE(id, type) case (id): value = (double)((const type *)mxGetData(a))[i]; break
            READ_VALUE(mxDOUBLE_CLASS, double);
            READ_VALUE(mxSINGLE_CLASS, float);
            READ_VALUE(mxUINT32_CLASS, uint32_t);
            READ_VALUE(mxINT32_CLASS, int32_t);
            READ_VALUE(mxUINT16_CLASS, uint16_t);
            READ_VALUE(mxINT16_CLASS, int16_t);
            READ_VALUE(mxUINT8_CLASS, uint8_t);
            READ_VALUE(mxINT8_CLASS, int8_t);
            default: invalid("Expected a real numeric array"); break;
        }
#undef READ_VALUE
        if (!isfinite(value) || value < 0 || value >= 0x1p64 || floor(value) != value) {
            invalid("Expected an integer in [0, 2^64)");
        }
        result = (uint64_t)value;
    }
    if (result > limit) { invalid("Integer exceeds the C argument range"); }
    return result;
}
static void numeric(const mxArray *a) {
    if (!mxIsNumeric(a) || mxIsComplex(a) || mxIsSparse(a)) {
        invalid("Expected full real numeric input");
    }
}
static uint64_t scalar_integer(const mxArray *a, uint64_t limit) {
    numeric(a);
    if (mxGetNumberOfElements(a) != 1) { invalid("Expected a scalar count or index"); }
    return integer_at(a, 0, limit);
}
static size_t nonzero(size_t n) { return n == 0 ? 1 : n; }
static double real_at(const mxArray *a, mwIndex i) {
    switch (mxGetClassID(a)) {
#define REAL_VALUE(id, type) case (id): return (double)((const type *)mxGetData(a))[i]
        REAL_VALUE(mxDOUBLE_CLASS, double);
        REAL_VALUE(mxSINGLE_CLASS, float);
        REAL_VALUE(mxUINT64_CLASS, uint64_t);
        REAL_VALUE(mxINT64_CLASS, int64_t);
        REAL_VALUE(mxUINT32_CLASS, uint32_t);
        REAL_VALUE(mxINT32_CLASS, int32_t);
        REAL_VALUE(mxUINT16_CLASS, uint16_t);
        REAL_VALUE(mxINT16_CLASS, int16_t);
        REAL_VALUE(mxUINT8_CLASS, uint8_t);
        REAL_VALUE(mxINT8_CLASS, int8_t);
        default: invalid("Expected numeric input"); return 0;
#undef REAL_VALUE
    }
}
static void *vector_data(const mxArray *a, mxClassID type) {
    numeric(a);
    if (mxGetNumberOfDimensions(a) != 2 || (mxGetM(a) > 1 && mxGetN(a) > 1)) {
        invalid("Expected a real vector");
    }
    const size_t n = mxGetNumberOfElements(a);
    void *data = mxCalloc(nonzero(n), type == mxSINGLE_CLASS ? sizeof(float) : sizeof(uint64_t));
    for (mwIndex i = 0; i < (mwIndex)n; ++i) {
        if (type == mxUINT64_CLASS) { ((uint64_t *)data)[i] = integer_at(a, i, UINT64_MAX); }
        else if (type == mxSINGLE_CLASS) { ((float *)data)[i] = (float)real_at(a, i); }
        else { ((double *)data)[i] = real_at(a, i); }
    }
    return data;
}
static mxArray *table_result(mxArray *storage, const mxArray *dim) {
    const char *fields[] = {"dim", "storage"};
    mxArray *out = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetField(out, 0, "dim", mxDuplicateArray(dim));
    mxSetField(out, 0, "storage", storage);
    return out;
}
static void read_table(const mxArray *a, rm_qmc_sobol_table *table) {
    if (!mxIsStruct(a) || mxGetNumberOfElements(a) != 1) { invalid("Expected a Sobol table"); }
    const mxArray *dim = mxGetField(a, 0, "dim");
    const mxArray *storage = mxGetField(a, 0, "storage");
    if (dim == NULL || storage == NULL || !mxIsUint64(storage) || mxIsComplex(storage) ||
        mxIsSparse(storage) || mxGetNumberOfElements(storage) != 4097) {
        invalid("Expected an initialized Sobol table");
    }
    if (rm_qmc_sobol_table_init((size_t)scalar_integer(dim, SIZE_MAX), table, NULL) != 0 ||
        memcmp(table, mxGetData(storage), sizeof(*table)) != 0) {
        invalid("Sobol table was modified");
    }
}
static mxArray *cbc_result(mxArray *generator, const void *criterion, int single) {
    const char *fields[] = {"generator", "criterion"};
    mxArray *out = mxCreateStructMatrix(1, 1, 2, fields);
    mxArray *value = mxCreateNumericMatrix(1, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    memcpy(mxGetData(value), criterion, mxGetElementSize(value));
    mxSetField(out, 0, "generator", generator);
    mxSetField(out, 0, "criterion", value);
    return out;
}
#include "ricemath_qmc_mex_table.h"
#define BINDING_COUNT (sizeof(bindings) / sizeof(bindings[0]))
#define ARRAY_COUNT (sizeof(array_bindings) / sizeof(array_bindings[0]))
static mwIndex input_index(const mxArray *a, const mwSize *shape, mwSize nd, mwIndex i) {
    mwIndex result = 0;
    mwSize stride = 1;
    const mwSize *dims = mxGetDimensions(a);
    for (mwSize d = 0; d < nd; ++d) {
        const mwSize size = d < mxGetNumberOfDimensions(a) ? dims[d] : 1;
        if (size != 1) { result += (i % shape[d]) * stride; }
        i /= shape[d];
        stride *= size;
    }
    return result;
}
static void fraction_set(mxArray *out, mwIndex i, const rm_qmc_fraction *f) {
    const uint64_t values[] = {f->num_lo, f->num_hi, f->den_lo, f->den_hi};
    for (int k = 0; k < 4; ++k) {
        mxArray *value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        *(uint64_t *)mxGetData(value) = values[k];
        mxSetFieldByNumber(out, i, k, value);
    }
}
static mwSize *broadcast_shape(const Binding *b, const mxArray *const *args,
                               mwSize *nd, int *single) {
    *nd = 2;
    *single = 0;
    for (int k = 0; k < b->argc; ++k) {
        if (!mxIsNumeric(args[k]) || mxIsComplex(args[k]) || mxIsSparse(args[k])) {
            invalid("Expected full real numeric arrays");
        }
        if (mxGetNumberOfDimensions(args[k]) > *nd) { *nd = mxGetNumberOfDimensions(args[k]); }
        *single |= mxIsSingle(args[k]);
    }
    mwSize *shape = mxCalloc((size_t)*nd, sizeof(*shape));
    for (mwSize d = 0; d < *nd; ++d) {
        shape[d] = 1;
        for (int k = 0; k < b->argc; ++k) {
            const mwSize size = d < mxGetNumberOfDimensions(args[k]) ?
                mxGetDimensions(args[k])[d] : 1;
            if (shape[d] != 1 && size != 1 && shape[d] != size) { invalid("Shapes disagree"); }
            if (size != 1) { shape[d] = size; }
        }
    }
    return shape;
}
static mxArray *evaluate(const Binding *b, const mxArray *const *args, rm_qmc_error_detail *detail) {
    mwSize nd = 2;
    int single = 0;
    mwSize *shape = broadcast_shape(b, args, &nd, &single);
    const mxClassID type = single && b->type == mxDOUBLE_CLASS ? mxSINGLE_CLASS : b->type;
    const char *fields[] = {"num_lo", "num_hi", "den_lo", "den_hi"};
    mxArray *out = type == mxSTRUCT_CLASS ? mxCreateStructArray(nd, shape, 4, fields) :
        mxCreateNumericArray(nd, shape, type, mxREAL);
    for (mwIndex i = 0; i < (mwIndex)mxGetNumberOfElements(out); ++i) {
        uint64_t values[3] = {0};
        for (int k = 0; k < b->argc; ++k) {
            values[k] = integer_at(args[k], input_index(args[k], shape, nd, i), b->limits[k]);
        }
        rm_qmc_fraction fraction = {0};
        void *dest = type == mxSTRUCT_CLASS ? (void *)&fraction :
            (void *)((unsigned char *)mxGetData(out) + (size_t)i * mxGetElementSize(out));
        const int32_t status = b->call(values, single, dest, detail);
        if (status != 0) { break; }
        if (type == mxSTRUCT_CLASS) { fraction_set(out, i, &fraction); }
    }
    mxFree(shape);
    return out;
}
static mxArray *error_result(const rm_qmc_error_detail *detail) {
    const char *fields[] = {"code", "set", "expected", "found", "index", "expected_value",
                            "found_value", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 9, fields);
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    mxArray *code = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
    mxArray *set = mxCreateNumericMatrix(1, 1, mxUINT32_CLASS, mxREAL);
    *(int32_t *)mxGetData(code) = detail->code;
    *(uint32_t *)mxGetData(set) = detail->set;
    mxSetFieldByNumber(out, 0, 0, code);
    mxSetFieldByNumber(out, 0, 1, set);
    for (int i = 0; i < 3; ++i) {
        mxArray *value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        *(uint64_t *)mxGetData(value) = integers[i];
        mxSetFieldByNumber(out, 0, i + 2, value);
    }
    mxSetFieldByNumber(out, 0, 5, mxCreateDoubleScalar(detail->expected_value));
    mxSetFieldByNumber(out, 0, 6, mxCreateDoubleScalar(detail->found_value));
    mxSetFieldByNumber(out, 0, 7, mxCreateString(detail->field));
    mxSetFieldByNumber(out, 0, 8, mxCreateString(detail->reason));
    return out;
}
static void finish_result(int nlhs, mxArray *plhs[], const rm_qmc_error_detail *detail) {
    if (detail->code != 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        if (nlhs < 2) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:qmc:%s",
                           rm_qmc_error_kind_name(detail->code));
            mexErrMsgIdAndTxt(identifier, "%s: %s (C status %d)", detail->field,
                              detail->reason, (int)detail->code);
        }
    }
    if (nlhs == 2) { plhs[1] = error_result(detail); }
}
static int single_inputs(int nrhs, const mxArray *prhs[]) {
    int single = 0;
    for (int i = 1; i < nrhs; ++i) { single |= mxIsSingle(prhs[i]); }
    return single;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected an export name"); }
    rm_qmc_error_detail detail = {0};
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_qmc_version());
        finish_result(nlhs, plhs, &detail);
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(BINDING_COUNT + ARRAY_COUNT + 1, 1);
        mxSetCell(plhs[0], 0, mxCreateString("version"));
        for (mwIndex i = 0; i < (mwIndex)BINDING_COUNT; ++i) {
            mxSetCell(plhs[0], i + 1, mxCreateString(bindings[i].name));
        }
        for (mwIndex i = 0; i < (mwIndex)ARRAY_COUNT; ++i) {
            mxSetCell(plhs[0], i + (mwIndex)BINDING_COUNT + 1, mxCreateString(array_bindings[i].name));
        }
        finish_result(nlhs, plhs, &detail);
        return;
    }
    for (size_t k = 0; k < BINDING_COUNT; ++k) {
        if (strcmp(name, bindings[k].name) == 0 && nrhs == bindings[k].argc + 1) {
            plhs[0] = evaluate(&bindings[k], prhs + 1, &detail);
            finish_result(nlhs, plhs, &detail);
            return;
        }
    }
    for (size_t k = 0; k < ARRAY_COUNT; ++k) {
        if (strcmp(name, array_bindings[k].name) == 0 && nrhs == array_bindings[k].argc + 1) {
            const int single = single_inputs(nrhs, prhs);
            (void)array_bindings[k].call(prhs + 1, single, &plhs[0], &detail);
            finish_result(nlhs, plhs, &detail);
            return;
        }
    }
    invalid("Unknown export or wrong argument count");
}
