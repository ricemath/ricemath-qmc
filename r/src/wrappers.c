/* Copyright (c) 2026 Kevin J. Rice. .Call wrappers over include/ricemath_qmc.h. */
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_qmc.h"

/* ---- arguments ---- */

static uint64_t u64_at(SEXP x, R_xlen_t i, const char *name) {
    if (TYPEOF(x) == REALSXP || TYPEOF(x) == INTSXP) {
        double v = TYPEOF(x) == REALSXP ? REAL(x)[i]
                   : (INTEGER(x)[i] == NA_INTEGER ? -1.0 : (double)INTEGER(x)[i]);
        if (!R_FINITE(v) || v < 0 || v > 9007199254740992.0 || v != (double)(uint64_t)v)
            Rf_error("%s: give a whole number from 0 to 2^53, or a character string", name);
        return (uint64_t)v;
    }
    if (TYPEOF(x) == STRSXP && STRING_ELT(x, i) != NA_STRING) {
        const char *s = CHAR(STRING_ELT(x, i));
        unsigned base = 10;
        uint64_t v = 0;
        if (s[0] == '0' && s[1] == 'x') { base = 16; s += 2; }
        if (*s == '\0') Rf_error("%s: empty number", name);
        for (; *s; s++) {
            unsigned d = *s >= '0' && *s <= '9' ? (unsigned)(*s - '0')
                         : *s >= 'a' && *s <= 'f' ? (unsigned)(*s - 'a') + 10u : 99u;
            if (d >= base || v > (UINT64_MAX - d) / base)
                Rf_error("%s: not a whole number from 0 to 18446744073709551615", name);
            v = v * base + d;
        }
        return v;
    }
    Rf_error("%s: give a number or a character string", name);
    return 0;
}

static uint64_t u64_one(SEXP x, const char *name) {
    if (XLENGTH(x) != 1) Rf_error("%s: give one value", name);
    return u64_at(x, 0, name);
}

static uint32_t u32_one(SEXP x, const char *name) {
    uint64_t v = u64_one(x, name);
    if (v > UINT32_MAX) Rf_error("%s: too large", name);
    return (uint32_t)v;
}

/* A count of output places. The limit keeps a wrong value from using all the memory. */
static size_t len_one(SEXP x, const char *name) {
    uint64_t v = u64_one(x, name);
    if (v > (UINT64_C(1) << 27)) Rf_error("%s: too large", name);
    return (size_t)v;
}

static const uint64_t *u64_vec(SEXP x, size_t *n, const char *name) {
    R_xlen_t i, len = XLENGTH(x);
    uint64_t *out = (uint64_t *)R_alloc((size_t)len + 1, sizeof *out);
    for (i = 0; i < len; i++) out[i] = u64_at(x, i, name);
    *n = (size_t)len;
    return out;
}

/* Doubles as double or float storage. */
static const void *float_vec(SEXP x, int single, size_t *n, const char *name) {
    R_xlen_t i, len = XLENGTH(x);
    float *f;
    if (TYPEOF(x) != REALSXP) Rf_error("%s: give a numeric (double) vector", name);
    *n = (size_t)len;
    if (!single) return REAL(x);
    f = (float *)R_alloc((size_t)len + 1, sizeof *f);
    for (i = 0; i < len; i++) f[i] = (float)REAL(x)[i];
    return f;
}

static void *buffer(size_t n, size_t size) {
    void *p = R_alloc(n + 1, (int)size);
    memset(p, 0, (n + 1) * size);
    return p;
}

/* ---- results ---- */

static SEXP failure(int32_t code, const rm_qmc_error_detail *d) {
    const char *names[] = {"code", "kind", "field", "reason", ""};
    char text[129];
    SEXP r = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(r, 0, Rf_ScalarInteger(code));
    SET_VECTOR_ELT(r, 1, Rf_mkString(rm_qmc_error_kind_name(code)));
    snprintf(text, sizeof d->field + 1, "%.*s", (int)sizeof d->field, d->field);
    SET_VECTOR_ELT(r, 2, Rf_mkString(text));
    snprintf(text, sizeof text, "%.*s", (int)sizeof d->reason, d->reason);
    SET_VECTOR_ELT(r, 3, Rf_mkString(text));
    Rf_setAttrib(r, R_ClassSymbol, Rf_mkString("rm_qmc_failure"));
    UNPROTECT(1);
    return r;
}

static SEXP floats_out(const void *p, int single, size_t n) {
    size_t i;
    SEXP r = Rf_allocVector(REALSXP, (R_xlen_t)n);
    for (i = 0; i < n; i++)
        REAL(r)[i] = single ? (double)((const float *)p)[i] : ((const double *)p)[i];
    return r;
}

/* 64-bit results are decimal strings: R has no 64-bit whole number. */
static SEXP u64s_out(const uint64_t *p, size_t n) {
    size_t i;
    char text[24];
    SEXP r = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)n));
    for (i = 0; i < n; i++) {
        snprintf(text, sizeof text, "%" PRIu64, p[i]);
        SET_STRING_ELT(r, (R_xlen_t)i, Rf_mkChar(text));
    }
    UNPROTECT(1);
    return r;
}

#define SINGLE int single = Rf_asLogical(s_single) == TRUE
#define FSIZE (single ? sizeof(float) : sizeof(double))
/* Call the double or the single form. F is a float pointer argument. */
#define D(p) ((double *)(p))
#define S(p) ((float *)(p))
#define CD(p) ((const double *)(p))
#define CS(p) ((const float *)(p))
#define DONE(value) return code ? failure(code, &detail) : (value)

/* ---- functions ---- */

SEXP w_version(void) { return Rf_mkString(rm_qmc_version()); }

SEXP w_radical_inverse(SEXP n, SEXP base, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; void *out = buffer(1, FSIZE);
    uint64_t i = u64_one(n, "n"); uint32_t b = u32_one(base, "base");
    int32_t code = single ? rm_qmc_radical_inverse_f32(i, b, S(out), &detail)
                          : rm_qmc_radical_inverse(i, b, D(out), &detail);
    DONE(floats_out(out, single, 1));
}

#define U64_TO_FLOAT(name, arg) \
SEXP w_##name(SEXP x, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; void *out = buffer(1, FSIZE); \
    uint64_t v = u64_one(x, arg); \
    int32_t code = single ? rm_qmc_##name##_f32(v, S(out), &detail) \
                          : rm_qmc_##name(v, D(out), &detail); \
    DONE(floats_out(out, single, 1)); \
}
U64_TO_FLOAT(van_der_corput, "n")
U64_TO_FLOAT(unit_from_u64, "x")

SEXP w_radical_inverse_exact(SEXP n, SEXP base) {
    rm_qmc_error_detail detail; rm_qmc_fraction f;
    uint64_t i = u64_one(n, "n"); uint32_t b = u32_one(base, "base");
    int32_t code = rm_qmc_radical_inverse_exact(i, b, &f, &detail);
    uint64_t parts[4];
    if (code) return failure(code, &detail);
    parts[0] = f.num_lo; parts[1] = f.num_hi; parts[2] = f.den_lo; parts[3] = f.den_hi;
    return u64s_out(parts, 4);
}

SEXP w_nth_prime(SEXP j) {
    rm_qmc_error_detail detail; uint32_t out = 0;
    int32_t code = rm_qmc_nth_prime((size_t)u64_one(j, "j"), &out, &detail);
    DONE(Rf_ScalarReal((double)out));
}

SEXP w_mix64(SEXP x) {
    rm_qmc_error_detail detail; uint64_t out = 0;
    int32_t code = rm_qmc_mix64(u64_one(x, "x"), &out, &detail);
    DONE(u64s_out(&out, 1));
}

SEXP w_dimension_seed(SEXP seed, SEXP j) {
    rm_qmc_error_detail detail; uint64_t out = 0;
    int32_t code = rm_qmc_dimension_seed(u64_one(seed, "seed"), (size_t)u64_one(j, "j"), &out, &detail);
    DONE(u64s_out(&out, 1));
}

SEXP w_owen_scramble_u64(SEXP x, SEXP seed) {
    rm_qmc_error_detail detail; uint64_t out = 0;
    int32_t code = rm_qmc_owen_scramble_u64(u64_one(x, "x"), u64_one(seed, "seed"), &out, &detail);
    DONE(u64s_out(&out, 1));
}

SEXP w_owen_van_der_corput(SEXP n, SEXP seed, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; void *out = buffer(1, FSIZE);
    uint64_t i = u64_one(n, "n"), k = u64_one(seed, "seed");
    int32_t code = single ? rm_qmc_owen_van_der_corput_f32(i, k, S(out), &detail)
                          : rm_qmc_owen_van_der_corput(i, k, D(out), &detail);
    DONE(floats_out(out, single, 1));
}

#define DIGITS(name) \
SEXP w_##name(SEXP n, SEXP base, SEXP seed, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; void *out = buffer(1, FSIZE); \
    uint64_t i = u64_one(n, "n"), k = u64_one(seed, "seed"); uint32_t b = u32_one(base, "base"); \
    int32_t code = single ? rm_qmc_##name##_f32(i, b, k, S(out), &detail) \
                          : rm_qmc_##name(i, b, k, D(out), &detail); \
    DONE(floats_out(out, single, 1)); \
}
DIGITS(scrambled_radical_inverse)
DIGITS(permuted_radical_inverse)

#define POINT(name) \
SEXP w_##name(SEXP n, SEXP dim, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; size_t len = len_one(dim, "dim"); \
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(n, "n"); \
    int32_t code = single ? rm_qmc_##name##_f32(i, S(out), len, &detail) \
                          : rm_qmc_##name(i, D(out), len, &detail); \
    DONE(floats_out(out, single, len)); \
}
POINT(halton_point)
POINT(sobol_point)

#define KEYED(name, arg) \
SEXP w_##name(SEXP n, SEXP key, SEXP dim, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; size_t len = len_one(dim, "dim"); \
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(n, "n"), k = u64_one(key, arg); \
    int32_t code = single ? rm_qmc_##name##_f32(i, k, S(out), len, &detail) \
                          : rm_qmc_##name(i, k, D(out), len, &detail); \
    DONE(floats_out(out, single, len)); \
}
KEYED(scrambled_halton_point, "seed")
KEYED(permuted_halton_point, "seed")
KEYED(leaped_halton_point, "leap")
KEYED(owen_sobol_point, "seed")
KEYED(digital_shift_sobol_point, "seed")
KEYED(lms_sobol_point, "seed")
KEYED(hammersley_point, "n_points")

SEXP w_lms_sobol_point_u64(SEXP n, SEXP seed, SEXP dim) {
    rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    uint64_t *out = buffer(len, sizeof *out);
    int32_t code = rm_qmc_lms_sobol_point_u64(u64_one(n, "n"), u64_one(seed, "seed"), out, len, &detail);
    DONE(u64s_out(out, len));
}

SEXP w_sobol_point_u64(SEXP n, SEXP dim) {
    rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    uint64_t *out = buffer(len, sizeof *out);
    int32_t code = rm_qmc_sobol_point_u64(u64_one(n, "n"), out, len, &detail);
    DONE(u64s_out(out, len));
}

SEXP w_interlaced_sobol_point_u64(SEXP n, SEXP alpha, SEXP dim) {
    rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    uint64_t *out = buffer(len, sizeof *out);
    int32_t code = rm_qmc_interlaced_sobol_point_u64(u64_one(n, "n"), u32_one(alpha, "alpha"), out, len, &detail);
    DONE(u64s_out(out, len));
}

SEXP w_interlaced_sobol_point(SEXP n, SEXP alpha, SEXP dim, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(n, "n"); uint32_t a = u32_one(alpha, "alpha");
    int32_t code = single ? rm_qmc_interlaced_sobol_point_f32(i, a, S(out), len, &detail)
                          : rm_qmc_interlaced_sobol_point(i, a, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

SEXP w_halton_points(SEXP start, SEXP dim, SEXP out_len, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t len = len_one(out_len, "count");
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(start, "start"); size_t d = (size_t)u64_one(dim, "dim");
    int32_t code = single ? rm_qmc_halton_points_f32(i, d, S(out), len, &detail)
                          : rm_qmc_halton_points(i, d, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

SEXP w_korobov_generator(SEXP a, SEXP n_points, SEXP dim) {
    rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    uint64_t *out = buffer(len, sizeof *out);
    int32_t code = rm_qmc_korobov_generator(u64_one(a, "a"), u64_one(n_points, "n_points"), out, len, &detail);
    DONE(u64s_out(out, len));
}

SEXP w_lattice_point(SEXP n, SEXP n_points, SEXP generator, SEXP dim, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t g_len, len = len_one(dim, "dim");
    const uint64_t *g = u64_vec(generator, &g_len, "generator");
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(n, "n"), m = u64_one(n_points, "n_points");
    int32_t code = single ? rm_qmc_lattice_point_f32(i, m, g, g_len, S(out), len, &detail)
                          : rm_qmc_lattice_point(i, m, g, g_len, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

SEXP w_shifted_lattice_point(SEXP n, SEXP n_points, SEXP generator, SEXP shift, SEXP dim, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t g_len, h_len, len = len_one(dim, "dim");
    const uint64_t *g = u64_vec(generator, &g_len, "generator");
    const void *h = float_vec(shift, single, &h_len, "shift");
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(n, "n"), m = u64_one(n_points, "n_points");
    int32_t code = single ? rm_qmc_shifted_lattice_point_f32(i, m, g, g_len, CS(h), h_len, S(out), len, &detail)
                          : rm_qmc_shifted_lattice_point(i, m, g, g_len, CD(h), h_len, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

SEXP w_cbc_generator(SEXP n_points, SEXP weights, SEXP dim, SEXP work_len, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t w_len, len = len_one(dim, "dim");
    const void *w = float_vec(weights, single, &w_len, "weights");
    uint64_t m = u64_one(n_points, "n_points");
    size_t wl = work_len == R_NilValue
                ? (size_t)(m < (UINT64_C(1) << 20) ? m : (UINT64_C(1) << 20))
                : len_one(work_len, "work_len");
    uint64_t *out = buffer(len, sizeof *out);
    void *work = buffer(wl, FSIZE), *score = buffer(1, FSIZE);
    int32_t code = single
        ? rm_qmc_cbc_generator_f32(m, CS(w), w_len, out, len, S(work), wl, S(score), &detail)
        : rm_qmc_cbc_generator(m, CD(w), w_len, out, len, D(work), wl, D(score), &detail);
    const char *names[] = {"generator", "criterion", ""};
    SEXP r;
    if (code) return failure(code, &detail);
    r = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(r, 0, u64s_out(out, len));
    SET_VECTOR_ELT(r, 1, floats_out(score, single, 1));
    UNPROTECT(1);
    return r;
}

SEXP w_lattice_criterion(SEXP n_points, SEXP generator, SEXP weights, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t g_len, w_len;
    const uint64_t *g = u64_vec(generator, &g_len, "generator");
    const void *w = float_vec(weights, single, &w_len, "weights");
    void *out = buffer(1, FSIZE); uint64_t m = u64_one(n_points, "n_points");
    int32_t code = single ? rm_qmc_lattice_criterion_f32(m, g, g_len, CS(w), w_len, S(out), &detail)
                          : rm_qmc_lattice_criterion(m, g, g_len, CD(w), w_len, D(out), &detail);
    DONE(floats_out(out, single, 1));
}

SEXP w_embedded_lattice_point(SEXP i, SEXP m_max, SEXP generator, SEXP dim, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t g_len, len = len_one(dim, "dim");
    const uint64_t *g = u64_vec(generator, &g_len, "generator");
    void *out = buffer(len, FSIZE); uint64_t k = u64_one(i, "i"); uint32_t m = u32_one(m_max, "m_max");
    int32_t code = single ? rm_qmc_embedded_lattice_point_f32(k, m, g, g_len, S(out), len, &detail)
                          : rm_qmc_embedded_lattice_point(k, m, g, g_len, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

SEXP w_embedded_lattice_point_u64(SEXP i, SEXP m_max, SEXP generator, SEXP dim) {
    rm_qmc_error_detail detail; size_t g_len, len = len_one(dim, "dim");
    const uint64_t *g = u64_vec(generator, &g_len, "generator");
    uint64_t *out = buffer(len, sizeof *out);
    int32_t code = rm_qmc_embedded_lattice_point_u64(u64_one(i, "i"), u32_one(m_max, "m_max"), g, g_len, out, len, &detail);
    DONE(u64s_out(out, len));
}

/* ---- Sobol table: a raw vector that R owns ---- */

static const rm_qmc_sobol_table *table_of(SEXP t) {
    if (TYPEOF(t) != RAWSXP || XLENGTH(t) != (R_xlen_t)sizeof(rm_qmc_sobol_table))
        Rf_error("table: give a table from qmc_sobol_table()");
    return (const rm_qmc_sobol_table *)(const void *)RAW(t);
}

SEXP w_sobol_table_init(SEXP dim) {
    rm_qmc_error_detail detail;
    SEXP t = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)sizeof(rm_qmc_sobol_table)));
    int32_t code;
    memset(RAW(t), 0, sizeof(rm_qmc_sobol_table));
    code = rm_qmc_sobol_table_init((size_t)u64_one(dim, "dim"),
                                   (rm_qmc_sobol_table *)(void *)RAW(t), &detail);
    UNPROTECT(1);
    DONE(t);
}

SEXP w_sobol_point_u64_with(SEXP table, SEXP n, SEXP dim) {
    rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    uint64_t *out = buffer(len, sizeof *out);
    int32_t code = rm_qmc_sobol_point_u64_with(table_of(table), u64_one(n, "n"), out, len, &detail);
    DONE(u64s_out(out, len));
}

SEXP w_sobol_point_with(SEXP table, SEXP n, SEXP dim, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t len = len_one(dim, "dim");
    const rm_qmc_sobol_table *t = table_of(table);
    void *out = buffer(len, FSIZE); uint64_t i = u64_one(n, "n");
    int32_t code = single ? rm_qmc_sobol_point_with_f32(t, i, S(out), len, &detail)
                          : rm_qmc_sobol_point_with(t, i, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

SEXP w_sobol_points_with(SEXP table, SEXP start, SEXP count, SEXP out_len, SEXP s_single) {
    SINGLE; rm_qmc_error_detail detail; size_t len = len_one(out_len, "out_len");
    const rm_qmc_sobol_table *t = table_of(table);
    void *out = buffer(len, FSIZE);
    uint64_t i = u64_one(start, "start"); size_t n = (size_t)u64_one(count, "count");
    int32_t code = single ? rm_qmc_sobol_points_with_f32(t, i, n, S(out), len, &detail)
                          : rm_qmc_sobol_points_with(t, i, n, D(out), len, &detail);
    DONE(floats_out(out, single, len));
}

#define DISCREPANCY(name) \
SEXP w_##name(SEXP points, SEXP dim, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; size_t n; \
    const void *p = float_vec(points, single, &n, "points"); \
    void *out = buffer(1, FSIZE); size_t d = (size_t)u64_one(dim, "dim"); \
    int32_t code = single ? rm_qmc_##name##_f32(CS(p), n, d, S(out), &detail) \
                          : rm_qmc_##name(CD(p), n, d, D(out), &detail); \
    DONE(floats_out(out, single, 1)); \
}
DISCREPANCY(l2_star_discrepancy_squared)
DISCREPANCY(centered_discrepancy_squared)
DISCREPANCY(wrap_around_discrepancy_squared)
DISCREPANCY(mixture_discrepancy_squared)
DISCREPANCY(symmetric_discrepancy_squared)
DISCREPANCY(unanchored_discrepancy_squared)

#define WEIGHTED(name) \
SEXP w_##name(SEXP points, SEXP dim, SEXP weights, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; size_t n, m; \
    const void *p = float_vec(points, single, &n, "points"); \
    const void *w = float_vec(weights, single, &m, "weights"); \
    void *out = buffer(1, FSIZE); size_t d = (size_t)u64_one(dim, "dim"); \
    int32_t code = single ? rm_qmc_##name##_f32(CS(p), n, d, CS(w), m, S(out), &detail) \
                          : rm_qmc_##name(CD(p), n, d, CD(w), m, D(out), &detail); \
    DONE(floats_out(out, single, 1)); \
}
WEIGHTED(weighted_l2_star_discrepancy_squared)
WEIGHTED(weighted_centered_discrepancy_squared)

#define STAR(name) \
SEXP w_##name(SEXP points, SEXP work_len, SEXP s_single) { \
    SINGLE; rm_qmc_error_detail detail; size_t n, m = len_one(work_len, "work_len"); \
    const void *p = float_vec(points, single, &n, "points"); \
    void *work = buffer(m, FSIZE), *out = buffer(1, FSIZE); \
    int32_t code = single ? rm_qmc_##name##_f32(CS(p), n, S(work), m, S(out), &detail) \
                          : rm_qmc_##name(CD(p), n, D(work), m, D(out), &detail); \
    DONE(floats_out(out, single, 1)); \
}
STAR(star_discrepancy_1d)
STAR(star_discrepancy_2d)

#define E(name, n) {"w_" #name, (DL_FUNC)&w_##name, n}
static const R_CallMethodDef entries[] = {
    E(version, 0), E(radical_inverse, 3), E(van_der_corput, 2), E(unit_from_u64, 2),
    E(radical_inverse_exact, 2), E(nth_prime, 1), E(mix64, 1), E(dimension_seed, 2),
    E(owen_scramble_u64, 2), E(owen_van_der_corput, 3), E(scrambled_radical_inverse, 4),
    E(permuted_radical_inverse, 4), E(halton_point, 3), E(sobol_point, 3),
    E(scrambled_halton_point, 4), E(permuted_halton_point, 4), E(leaped_halton_point, 4),
    E(owen_sobol_point, 4), E(digital_shift_sobol_point, 4), E(lms_sobol_point, 4),
    E(hammersley_point, 4), E(lms_sobol_point_u64, 3), E(sobol_point_u64, 2),
    E(interlaced_sobol_point_u64, 3), E(interlaced_sobol_point, 4), E(halton_points, 4),
    E(korobov_generator, 3), E(lattice_point, 5), E(shifted_lattice_point, 6),
    E(cbc_generator, 5), E(lattice_criterion, 4), E(embedded_lattice_point, 5),
    E(embedded_lattice_point_u64, 4), E(sobol_table_init, 1), E(sobol_point_u64_with, 3),
    E(sobol_point_with, 4), E(sobol_points_with, 5), E(l2_star_discrepancy_squared, 3),
    E(centered_discrepancy_squared, 3), E(wrap_around_discrepancy_squared, 3),
    E(mixture_discrepancy_squared, 3), E(symmetric_discrepancy_squared, 3),
    E(unanchored_discrepancy_squared, 3), E(weighted_l2_star_discrepancy_squared, 4),
    E(weighted_centered_discrepancy_squared, 4), E(star_discrepancy_1d, 3),
    E(star_discrepancy_2d, 3), {NULL, NULL, 0}};

void R_init_ricemathqmc(DllInfo *dll) {
    R_registerRoutines(dll, NULL, entries, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
