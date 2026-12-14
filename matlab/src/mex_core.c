/* Scalar C ABI gateway. Copyright (c) 2026 Kevin J. Rice */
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
#include "ricemath_qmc_mex_table.h"
#define BINDING_COUNT (sizeof(bindings) / sizeof(bindings[0]))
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
        const mxArray *scalar = a;
        double value = 0;
        switch (mxGetClassID(scalar)) {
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
static mxArray *fraction_array(mwSize nd, const mwSize *shape) {
    const char *fields[] = {"num_lo", "num_hi", "den_lo", "den_hi"};
    return mxCreateStructArray(nd, shape, 4, fields);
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
static mxArray *evaluate(const Binding *b, const mxArray *const *args) {
    mwSize nd = 2;
    int single = 0;
    mwSize *shape = broadcast_shape(b, args, &nd, &single);
    const mxClassID type = single && b->type == mxDOUBLE_CLASS ? mxSINGLE_CLASS : b->type;
    mxArray *out = type == mxSTRUCT_CLASS ? fraction_array(nd, shape) :
        mxCreateNumericArray(nd, shape, type, mxREAL);
    for (mwIndex i = 0; i < (mwIndex)mxGetNumberOfElements(out); ++i) {
        uint64_t values[3] = {0};
        for (int k = 0; k < b->argc; ++k) {
            values[k] = integer_at(args[k], input_index(args[k], shape, nd, i), b->limits[k]);
        }
        rm_qmc_fraction fraction = {0};
        rm_qmc_error_detail detail = {0};
        void *dest = type == mxSTRUCT_CLASS ? (void *)&fraction :
            (void *)((unsigned char *)mxGetData(out) + (size_t)i * mxGetElementSize(out));
        const int32_t status = b->call(values, single, dest, &detail);
        if (status != 0) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:qmc:%s",
                           rm_qmc_error_kind_name(status));
            mexErrMsgIdAndTxt(identifier, "%s: %s (C status %d)", detail.field,
                              detail.reason, (int)status);
        }
        if (type == mxSTRUCT_CLASS) { fraction_set(out, i, &fraction); }
    }
    mxFree(shape);
    return out;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected an export name"); }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_qmc_version());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(BINDING_COUNT + 1, 1);
        mxSetCell(plhs[0], 0, mxCreateString("version"));
        for (mwIndex i = 0; i < (mwIndex)BINDING_COUNT; ++i) {
            mxSetCell(plhs[0], i + 1, mxCreateString(bindings[i].name));
        }
        return;
    }
    for (size_t k = 0; k < BINDING_COUNT; ++k) {
        if (strcmp(name, bindings[k].name) == 0 && nrhs == bindings[k].argc + 1) {
            plhs[0] = evaluate(&bindings[k], prhs + 1);
            return;
        }
    }
    invalid("Unknown export or wrong argument count");
}
