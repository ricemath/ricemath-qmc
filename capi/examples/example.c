#include "ricemath_qmc.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static rm_qmc_sobol_table table;
static void require_ok(int32_t code)
{
    if (code != RM_QMC_OK) { exit(1); }
}

int main(void)
{
    double value = 0;
    double point[3] = {0};
    double points[12] = {0};
    float point_f32[3] = {0};
    const uint64_t generator[2] = {1, 55};
    rm_qmc_fraction fraction = {0, 0, 0, 0};
    rm_qmc_error_detail detail;
    int32_t code;
    for (uint64_t n = 1; n <= 3; ++n) {
        require_ok(rm_qmc_van_der_corput(n, &value, NULL));
        (void)printf("van_der_corput(%" PRIu64 ") = %.17g\n", n, value);
    }
    require_ok(rm_qmc_radical_inverse_exact(5, 3, &fraction, NULL));
    (void)printf("radical_inverse_exact(5, 3) = %" PRIu64 "/%" PRIu64 "\n",
                 fraction.num_lo, fraction.den_lo);
    require_ok(rm_qmc_halton_point(5, point, 3, NULL));
    (void)printf("halton_point(5) = %.17g %.17g %.17g\n", point[0], point[1], point[2]);
    require_ok(rm_qmc_halton_point_f32(5, point_f32, 3, NULL));
    (void)printf("halton_point_f32(5) = %.9g %.9g %.9g\n",
                 (double)point_f32[0], (double)point_f32[1], (double)point_f32[2]);
    require_ok(rm_qmc_sobol_table_init(3, &table, NULL));
    require_ok(rm_qmc_sobol_points_with(&table, 0, 4, points, 12, NULL));
    for (size_t i = 0; i < 4; ++i) {
        (void)printf("sobol_point(%zu) = %.17g %.17g %.17g\n",
                     i, points[3 * i], points[3 * i + 1], points[3 * i + 2]);
    }
    require_ok(rm_qmc_l2_star_discrepancy_squared(points, 12, 3, &value, NULL));
    (void)printf("l2_star_discrepancy_squared = %.17g\n", value);
    require_ok(rm_qmc_lattice_point(3, 89, generator, 2, point, 2, NULL));
    (void)printf("lattice_point(3, 89) = %.17g %.17g\n", point[0], point[1]);
    code = rm_qmc_radical_inverse(5, 1, &value, &detail);
    (void)printf("radical_inverse(5, 1): code=%" PRId32 " kind=%" PRId32
                 " position=%" PRId32 " name=%s\n", code, rm_qmc_error_kind(code),
                 code / 256 - 1, rm_qmc_error_kind_name(code));
    (void)printf("field=%s\n", detail.field);
    return code == RM_QMC_INVALID_INPUT + 256 * 2 ? 0 : 1;
}
