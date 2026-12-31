#ifndef XLL_SHAPES
#define XLL_SHAPES
#define TYPE_b "QB$"
#define TYPE_bb "QBB$"
#define TYPE_bbb "QBBB$"
#define TYPE_bbbb "QBBBB$"
#define TYPE_bbqb "QBBQB$"
#define TYPE_bbqqb "QBBQQB$"
#define TYPE_bqbb "QBQBB$"
#define TYPE_bqq "QBQQ$"
#define TYPE_qb "QQB$"
#define TYPE_none "Q$"
#endif
UDF(radical_inverse, RADICAL_INVERSE, bb, "radical inverse; dimensionless, indices and lengths in integers.")
UDF(van_der_corput, VAN_DER_CORPUT, b, "van der corput; dimensionless, indices and lengths in integers.")
UDF(unit_from_u64, UNIT_FROM_U64, b, "unit from u64; dimensionless, indices and lengths in integers.")
UDF(owen_van_der_corput, OWEN_VAN_DER_CORPUT, bb, "owen van der corput; dimensionless, indices and lengths in integers.")
UDF(nth_prime, NTH_PRIME, b, "nth prime; dimensionless, indices and lengths in integers.")
UDF(mix64, MIX64, b, "mix64; dimensionless, indices and lengths in integers.")
UDF(dimension_seed, DIMENSION_SEED, bb, "dimension seed; dimensionless, indices and lengths in integers.")
UDF(owen_scramble_u64, OWEN_SCRAMBLE_U64, bb, "owen scramble u64; dimensionless, indices and lengths in integers.")
UDF(halton_point, HALTON_POINT, bb, "halton point; dimensionless, indices and lengths in integers.")
UDF(scrambled_radical_inverse, SCRAMBLED_RADICAL_INVERSE, bbb, "scrambled radical inverse; dimensionless, indices and lengths in integers.")
UDF(scrambled_halton_point, SCRAMBLED_HALTON_POINT, bbb, "scrambled halton point; dimensionless, indices and lengths in integers.")
UDF(leaped_halton_point, LEAPED_HALTON_POINT, bbb, "leaped halton point; dimensionless, indices and lengths in integers.")
UDF(owen_sobol_point, OWEN_SOBOL_POINT, bbb, "owen sobol point; dimensionless, indices and lengths in integers.")
UDF(korobov_generator, KOROBOV_GENERATOR, bbb, "korobov generator; dimensionless, indices and lengths in integers.")
UDF(lattice_point, LATTICE_POINT, bbqb, "lattice point; dimensionless, indices and lengths in integers.")
UDF(shifted_lattice_point, SHIFTED_LATTICE_POINT, bbqqb, "shifted lattice point; dimensionless, indices and lengths in integers.")
UDF(sobol_point, SOBOL_POINT, bb, "sobol point; dimensionless, indices and lengths in integers.")
UDF(sobol_point_u64, SOBOL_POINT_U64, bb, "sobol point u64; dimensionless, indices and lengths in integers.")
UDF(sobol_point_u64_with, SOBOL_POINT_U64_WITH, bbb, "sobol point u64 with; dimensionless, indices and lengths in integers.")
UDF(sobol_point_with, SOBOL_POINT_WITH, bbb, "sobol point with; dimensionless, indices and lengths in integers.")
UDF(sobol_points_with, SOBOL_POINTS_WITH, bbbb, "sobol points with; dimensionless, indices and lengths in integers.")
UDF(l2_star_discrepancy_squared, L2_STAR_DISCREPANCY_SQUARED, plain, "l2 star discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(centered_discrepancy_squared, CENTERED_DISCREPANCY_SQUARED, plain, "centered discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(wrap_around_discrepancy_squared, WRAP_AROUND_DISCREPANCY_SQUARED, plain, "wrap around discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(mixture_discrepancy_squared, MIXTURE_DISCREPANCY_SQUARED, plain, "mixture discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(symmetric_discrepancy_squared, SYMMETRIC_DISCREPANCY_SQUARED, plain, "symmetric discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(unanchored_discrepancy_squared, UNANCHORED_DISCREPANCY_SQUARED, plain, "unanchored discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(weighted_l2_star_discrepancy_squared, WEIGHTED_L2_STAR_DISCREPANCY_SQUARED, weighted, "weighted l2 star discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(weighted_centered_discrepancy_squared, WEIGHTED_CENTERED_DISCREPANCY_SQUARED, weighted, "weighted centered discrepancy squared; dimensionless, indices and lengths in integers.")
UDF(star_discrepancy_1d, STAR_DISCREPANCY_1D, qb, "star discrepancy 1d; dimensionless, indices and lengths in integers.")
UDF(star_discrepancy_2d, STAR_DISCREPANCY_2D, qb, "star discrepancy 2d; dimensionless, indices and lengths in integers.")
UDF(cbc_generator, CBC_GENERATOR, bqbb, "cbc generator; dimensionless, indices and lengths in integers.")
UDF(lattice_criterion, LATTICE_CRITERION, bqq, "lattice criterion; dimensionless, indices and lengths in integers.")
UDF(embedded_lattice_point, EMBEDDED_LATTICE_POINT, bbqb, "embedded lattice point; dimensionless, indices and lengths in integers.")
UDF(radical_inverse_exact, RADICAL_INVERSE_EXACT, bb, "radical inverse exact; dimensionless, indices and lengths in integers.")
UDF(embedded_lattice_point_u64, EMBEDDED_LATTICE_POINT_U64, bbqb, "embedded lattice point u64; dimensionless, indices and lengths in integers.")
UDF(permuted_radical_inverse, PERMUTED_RADICAL_INVERSE, bbb, "permuted radical inverse; dimensionless, indices and lengths in integers.")
UDF(permuted_halton_point, PERMUTED_HALTON_POINT, bbb, "permuted halton point; dimensionless, indices and lengths in integers.")
UDF(digital_shift_sobol_point, DIGITAL_SHIFT_SOBOL_POINT, bbb, "digital shift sobol point; dimensionless, indices and lengths in integers.")
UDF(lms_sobol_point_u64, LMS_SOBOL_POINT_U64, bbb, "lms sobol point u64; dimensionless, indices and lengths in integers.")
UDF(lms_sobol_point, LMS_SOBOL_POINT, bbb, "lms sobol point; dimensionless, indices and lengths in integers.")
UDF(interlaced_sobol_point_u64, INTERLACED_SOBOL_POINT_U64, bbb, "interlaced sobol point u64; dimensionless, indices and lengths in integers.")
UDF(interlaced_sobol_point, INTERLACED_SOBOL_POINT, bbb, "interlaced sobol point; dimensionless, indices and lengths in integers.")
UDF(halton_points, HALTON_POINTS, bbb, "halton points; dimensionless, indices and lengths in integers.")
UDF(hammersley_point, HAMMERSLEY_POINT, bbb, "hammersley point; dimensionless, indices and lengths in integers.")
UDF(version, VERSION, none, "version; text of the library version.")
