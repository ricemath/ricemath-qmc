#include "ricemath_qmc.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static int failures; static unsigned int checks;
static rm_qmc_sobol_table table;
static void check(int passed, const char *name)
{
    ++checks;
    if (!passed) { (void)printf("FAIL: %s\n", name); failures = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define CALL(expr) CHECK((expr) == 0)
#define FLOAT_CHECKS(T, S, tolerance) \
static void range##S(const T *values, size_t len) \
{ \
    for (size_t j = 0; j < len; ++j) { CHECK(values[j] >= 0 && values[j] < 1); } \
} \
static void test##S(void) \
{ \
    T out = 0; T point[8] = {0}; T batch[32] = {0}; const T shift[2] = {(T)0.5, (T)0.5}; \
    const T half[1] = {(T)0.5}; const uint64_t generator[2] = {1, 3}; \
    CALL(rm_qmc_van_der_corput##S(1, &out, NULL)); CHECK(out == (T)0.5); \
    CALL(rm_qmc_radical_inverse##S(5, 2, &out, NULL)); CHECK(out == (T)0.625); \
    CALL(rm_qmc_halton_point##S(5, point, 2, NULL)); CHECK(point[0] == (T)0.625); \
    CALL(rm_qmc_radical_inverse##S(5, 3, &out, NULL)); CHECK(point[1] == out); \
    CALL(rm_qmc_sobol_point##S(0, point, 4, NULL)); \
    for (size_t j = 0; j < 4; ++j) { CHECK(point[j] == 0); } \
    CALL(rm_qmc_sobol_points_with##S(&table, 3, 4, batch, 32, NULL)); \
    for (uint64_t n = 3; n < 7; ++n) { \
        T direct[8] = {0}; \
        CALL(rm_qmc_sobol_point##S(n, direct, 8, NULL)); \
        CALL(rm_qmc_sobol_point_with##S(&table, n, point, 8, NULL)); \
        for (size_t j = 0; j < 8; ++j) { \
            CHECK(point[j] == direct[j]); CHECK(batch[(n - 3) * 8 + j] == direct[j]); \
        } \
    } \
    CALL(rm_qmc_unit_from_u64##S(UINT64_MAX, &out, NULL)); range##S(&out, 1); \
    CALL(rm_qmc_owen_van_der_corput##S(5, 7, &out, NULL)); range##S(&out, 1); \
    CALL(rm_qmc_scrambled_radical_inverse##S(5, 3, 7, &out, NULL)); range##S(&out, 1); \
    CALL(rm_qmc_scrambled_halton_point##S(5, 7, point, 2, NULL)); range##S(point, 2); \
    CALL(rm_qmc_leaped_halton_point##S(5, 3, point, 2, NULL)); range##S(point, 2); \
    CALL(rm_qmc_owen_sobol_point##S(5, 7, point, 2, NULL)); range##S(point, 2); \
    CALL(rm_qmc_hammersley_point##S(5, 16, point, 2, NULL)); range##S(point, 2); \
    CALL(rm_qmc_halton_points##S(3, 2, point, 8, NULL)); range##S(point, 8); \
    CALL(rm_qmc_lattice_point##S(3, 16, generator, 2, point, 2, NULL)); range##S(point, 2); \
    CALL(rm_qmc_shifted_lattice_point##S(3, 16, generator, 2, shift, 2, point, 2, NULL)); range##S(point, 2); \
    CALL(rm_qmc_l2_star_discrepancy_squared##S(half, 1, 1, &out, NULL)); \
    CHECK(fabs((double)out - 1.0 / 12.0) < (tolerance)); \
    CALL(rm_qmc_centered_discrepancy_squared##S(half, 1, 1, &out, NULL)); range##S(&out, 1); \
    CALL(rm_qmc_wrap_around_discrepancy_squared##S(half, 1, 1, &out, NULL)); range##S(&out, 1); \
    CALL(rm_qmc_mixture_discrepancy_squared##S(half, 1, 1, &out, NULL)); range##S(&out, 1); \
    T work[4] = {0}; const T zero[2] = {0}; uint64_t vector[2] = {0}; \
    CALL(rm_qmc_weighted_l2_star_discrepancy_squared##S(half, 1, 1, zero, 1, &out, NULL)); CHECK(out == 0); \
    CHECK(rm_qmc_weighted_l2_star_discrepancy_squared##S(half, 1, 1, zero, 0, &out, NULL) == 1026); \
    CALL(rm_qmc_weighted_centered_discrepancy_squared##S(half, 1, 1, zero, 1, &out, NULL)); CHECK(out == 0); \
    CHECK(rm_qmc_weighted_centered_discrepancy_squared##S(half, 1, 1, zero, 0, &out, NULL) == 1026); \
    CALL(rm_qmc_symmetric_discrepancy_squared##S(zero, 2, 1, &out, NULL)); CHECK(out == (T)(1.0 + 1.0 / 3.0)); \
    CHECK(rm_qmc_symmetric_discrepancy_squared##S(half, 1, 0, &out, NULL) == 769); \
    CALL(rm_qmc_unanchored_discrepancy_squared##S(zero, 1, 1, &out, NULL)); CHECK(out == (T)(1.0 / 12.0)); \
    CHECK(rm_qmc_unanchored_discrepancy_squared##S(half, 1, 0, &out, NULL) == 769); \
    CALL(rm_qmc_star_discrepancy_1d##S(half, 1, work, 4, &out, NULL)); CHECK(out == (T)0.5); \
    CHECK(rm_qmc_star_discrepancy_1d##S(half, 1, work, 0, &out, NULL) == 770); \
    CALL(rm_qmc_star_discrepancy_2d##S(zero, 2, work, 4, &out, NULL)); CHECK(out == 1); \
    CHECK(rm_qmc_star_discrepancy_2d##S(zero, 2, work, 0, &out, NULL) == 770); \
    CALL(rm_qmc_cbc_generator##S(4, zero, 2, vector, 2, work, 4, &out, NULL)); CHECK(out == 0); \
    CHECK(vector[0] == 1 && vector[1] == 1); \
    CHECK(rm_qmc_cbc_generator##S(0, zero, 2, vector, 2, work, 4, &out, NULL) == 257); \
    CALL(rm_qmc_lattice_criterion##S(4, generator, 2, zero, 2, &out, NULL)); CHECK(out == 0); \
    CHECK(rm_qmc_lattice_criterion##S(0, generator, 2, zero, 2, &out, NULL) == 257); \
    CALL(rm_qmc_embedded_lattice_point##S(2, 5, generator, 2, point, 2, NULL)); CHECK(point[0] == (T)0.25 && point[1] == (T)0.75); \
    CHECK(rm_qmc_embedded_lattice_point##S(2, 0, generator, 2, point, 2, NULL) == 513); \
    out = (T)-1; CHECK(rm_qmc_radical_inverse##S(5, 1, &out, NULL) == 513); CHECK(out == (T)-1); \
    CHECK(rm_qmc_lattice_point##S(3, 16, generator, 2, point, 3, NULL) == 770); \
    CHECK(rm_qmc_halton_point##S(5, NULL, 0, NULL) == 515); \
}
FLOAT_CHECKS(double, , 1e-15)
FLOAT_CHECKS(float, _f32, 1e-6)

static void integer_checks(void)
{
    rm_qmc_fraction fraction = {0, 0, 0, 0};
    uint32_t prime = 0; uint64_t word = 0;
    uint64_t generator[2] = {0}; uint64_t direct[8] = {0}; uint64_t cached[8] = {0};
    CHECK(sizeof(rm_qmc_fraction) == 32);
    CHECK(sizeof(fraction.num_lo) == 8); CHECK(sizeof(fraction.num_hi) == 8);
    CHECK(sizeof(fraction.den_lo) == 8); CHECK(sizeof(fraction.den_hi) == 8);
    CHECK(offsetof(rm_qmc_fraction, num_lo) == 0); CHECK(offsetof(rm_qmc_fraction, num_hi) == 8);
    CHECK(offsetof(rm_qmc_fraction, den_lo) == 16); CHECK(offsetof(rm_qmc_fraction, den_hi) == 24);
    CHECK(sizeof(rm_qmc_sobol_table) == 32776);
    CHECK(RM_QMC_MAX_DIMENSION == 1000); CHECK(RM_QMC_SOBOL_TABLE_CAPACITY == 64);
    CALL(rm_qmc_radical_inverse_exact(5, 2, &fraction, NULL));
    CHECK(fraction.num_lo == 5 && fraction.den_lo == 8); CHECK(fraction.num_hi == 0 && fraction.den_hi == 0);
    CALL(rm_qmc_nth_prime(3, &prime, NULL)); CHECK(prime == 7);
    CALL(rm_qmc_mix64(1, &word, NULL)); CALL(rm_qmc_dimension_seed(7, 2, &word, NULL));
    CALL(rm_qmc_owen_scramble_u64(1, 7, &word, NULL)); CALL(rm_qmc_korobov_generator(3, 16, generator, 2, NULL));
    CALL(rm_qmc_sobol_point_u64(3, direct, 8, NULL));
    CALL(rm_qmc_sobol_point_u64_with(&table, 3, cached, 8, NULL)); CHECK(memcmp(direct, cached, sizeof(direct)) == 0);
    CHECK(rm_qmc_sobol_table_init(65, &table, NULL) == 257);
}
int main(void)
{
    static const char *const names[] = {"ok", "invalid_input", "length_mismatch",
                                       "null_pointer", "panic", "unknown_error"};
    CALL(rm_qmc_sobol_table_init(8, &table, NULL));
    test(); test_f32(); integer_checks();
    CHECK(rm_qmc_error_kind(513) == 1); CHECK(strcmp(rm_qmc_error_kind_name(513), "invalid_input") == 0);
    CHECK(strcmp(rm_qmc_error_kind_name(770), "length_mismatch") == 0);
    for (int32_t i = 0; i < 6; ++i) { CHECK(strcmp(rm_qmc_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_qmc_error_kind_name(99), "unknown") == 0); CHECK(rm_qmc_version()[0] != '\0');
    (void)printf("%u checks\n", checks); return failures;
}
