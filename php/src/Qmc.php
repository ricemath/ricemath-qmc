<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qmc.h

declare(strict_types=1);

namespace RiceMath\Qmc;

/** All the functions of the C library, as static methods. */
final class Qmc
{
    public const OK = 0;
    public const INVALID_INPUT = 1;
    public const LENGTH_MISMATCH = 2;
    public const NULL_POINTER = 3;
    public const PANIC = 4;
    public const UNKNOWN_ERROR = 5;
    public const MAX_DIMENSION = 1000;
    public const DETAIL_EXPECTED = 1;
    public const DETAIL_FOUND = 2;
    public const DETAIL_INDEX = 4;
    public const DETAIL_EXPECTED_VALUE = 8;
    public const DETAIL_FOUND_VALUE = 16;
    public const SOBOL_TABLE_CAPACITY = 64;

    /** Call rm_qmc_error_kind: code: int32_t. */
    public static function errorKind(int $code): int
    {
        $ffi = Support::ffi();
        return $ffi->rm_qmc_error_kind($code);
    }

    /** Call rm_qmc_error_kind_name: code: int32_t. */
    public static function errorKindName(int $code): string
    {
        $ffi = Support::ffi();
        return \FFI::string($ffi->rm_qmc_error_kind_name($code));
    }

    /** Call rm_qmc_version. */
    public static function version(): string
    {
        $ffi = Support::ffi();
        return \FFI::string($ffi->rm_qmc_version());
    }

    /** Call rm_qmc_radical_inverse: n: whole number; base: whole number. */
    public static function radicalInverse(int $n, int $base): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_radical_inverse($n, $base, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_radical_inverse_f32: n: whole number; base: whole number. */
    public static function radicalInverseF32(int $n, int $base): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_radical_inverse_f32($n, $base, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_van_der_corput: n: whole number. */
    public static function vanDerCorput(int $n): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_van_der_corput($n, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_van_der_corput_f32: n: whole number. */
    public static function vanDerCorputF32(int $n): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_van_der_corput_f32($n, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_unit_from_u64: x: whole number. */
    public static function unitFromU64(int $x): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_unit_from_u64($x, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_unit_from_u64_f32: x: whole number. */
    public static function unitFromU64F32(int $x): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_unit_from_u64_f32($x, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_radical_inverse_exact: n: whole number; base: whole number. */
    public static function radicalInverseExact(int $n, int $base): Fraction
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'rm_qmc_fraction', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_radical_inverse_exact($n, $base, $outC, $detail);
        Support::check($code, $detail);
        return new Fraction($outC[0]->num_lo, $outC[0]->num_hi, $outC[0]->den_lo, $outC[0]->den_hi);
    }

    /** Call rm_qmc_nth_prime: j: count. */
    public static function nthPrime(int $j): int
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint32_t', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_nth_prime($j, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_halton_point: n: whole number. */
    public static function haltonPoint(int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_halton_point($n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_halton_point_f32: n: whole number. */
    public static function haltonPointF32(int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_halton_point_f32($n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_mix64: x: whole number. */
    public static function mix64(int $x): int
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_mix64($x, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_dimension_seed: seed: whole number; j: count. */
    public static function dimensionSeed(int $seed, int $j): int
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_dimension_seed($seed, $j, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_owen_van_der_corput: n: whole number; seed: whole number. */
    public static function owenVanDerCorput(int $n, int $seed): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_owen_van_der_corput($n, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_owen_van_der_corput_f32: n: whole number; seed: whole number. */
    public static function owenVanDerCorputF32(int $n, int $seed): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_owen_van_der_corput_f32($n, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_owen_scramble_u64: x: whole number; seed: whole number. */
    public static function owenScrambleU64(int $x, int $seed): int
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_owen_scramble_u64($x, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_scrambled_radical_inverse: n: whole number; base: whole number; seed: whole number. */
    public static function scrambledRadicalInverse(int $n, int $base, int $seed): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_scrambled_radical_inverse($n, $base, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_scrambled_radical_inverse_f32: n: whole number; base: whole number; seed: whole number. */
    public static function scrambledRadicalInverseF32(int $n, int $base, int $seed): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_scrambled_radical_inverse_f32($n, $base, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_scrambled_halton_point: n: whole number; seed: whole number. */
    public static function scrambledHaltonPoint(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_scrambled_halton_point($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_scrambled_halton_point_f32: n: whole number; seed: whole number. */
    public static function scrambledHaltonPointF32(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_scrambled_halton_point_f32($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_leaped_halton_point: n: whole number; leap: whole number. */
    public static function leapedHaltonPoint(int $n, int $leap, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_leaped_halton_point($n, $leap, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_leaped_halton_point_f32: n: whole number; leap: whole number. */
    public static function leapedHaltonPointF32(int $n, int $leap, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_leaped_halton_point_f32($n, $leap, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_permuted_radical_inverse: n: whole number; base: whole number; seed: whole number. */
    public static function permutedRadicalInverse(int $n, int $base, int $seed): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_permuted_radical_inverse($n, $base, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_permuted_radical_inverse_f32: n: whole number; base: whole number; seed: whole number. */
    public static function permutedRadicalInverseF32(int $n, int $base, int $seed): float
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_permuted_radical_inverse_f32($n, $base, $seed, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_permuted_halton_point: n: whole number; seed: whole number. */
    public static function permutedHaltonPoint(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_permuted_halton_point($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_permuted_halton_point_f32: n: whole number; seed: whole number. */
    public static function permutedHaltonPointF32(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_permuted_halton_point_f32($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_owen_sobol_point: n: whole number; seed: whole number. */
    public static function owenSobolPoint(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_owen_sobol_point($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_owen_sobol_point_f32: n: whole number; seed: whole number. */
    public static function owenSobolPointF32(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_owen_sobol_point_f32($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_digital_shift_sobol_point: n: whole number; seed: whole number. */
    public static function digitalShiftSobolPoint(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_digital_shift_sobol_point($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_digital_shift_sobol_point_f32: n: whole number; seed: whole number. */
    public static function digitalShiftSobolPointF32(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_digital_shift_sobol_point_f32($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_lms_sobol_point_u64: n: whole number; seed: whole number. */
    public static function lmsSobolPointU64(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lms_sobol_point_u64($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_lms_sobol_point: n: whole number; seed: whole number. */
    public static function lmsSobolPoint(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lms_sobol_point($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_lms_sobol_point_f32: n: whole number; seed: whole number. */
    public static function lmsSobolPointF32(int $n, int $seed, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lms_sobol_point_f32($n, $seed, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_hammersley_point: i: whole number; nPoints: whole number. */
    public static function hammersleyPoint(int $i, int $nPoints, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_hammersley_point($i, $nPoints, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_hammersley_point_f32: i: whole number; nPoints: whole number. */
    public static function hammersleyPointF32(int $i, int $nPoints, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_hammersley_point_f32($i, $nPoints, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_halton_points: start: whole number; dim: count. */
    public static function haltonPoints(int $start, int $dim, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_halton_points($start, $dim, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_halton_points_f32: start: whole number; dim: count. */
    public static function haltonPointsF32(int $start, int $dim, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_halton_points_f32($start, $dim, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_korobov_generator: a: whole number; nPoints: whole number. */
    public static function korobovGenerator(int $a, int $nPoints, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_korobov_generator($a, $nPoints, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_lattice_point: n: whole number; nPoints: whole number; generator: list of whole number. */
    public static function latticePoint(int $n, int $nPoints, array $generator, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lattice_point($n, $nPoints, $generatorC, count($generator), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_lattice_point_f32: n: whole number; nPoints: whole number; generator: list of whole number. */
    public static function latticePointF32(int $n, int $nPoints, array $generator, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lattice_point_f32($n, $nPoints, $generatorC, count($generator), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_shifted_lattice_point: n: whole number; nPoints: whole number; generator: list of whole number; shift: list of float. */
    public static function shiftedLatticePoint(int $n, int $nPoints, array $generator, array $shift, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $shiftC = Support::input($ffi, 'double', $shift, 'shift');
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_shifted_lattice_point($n, $nPoints, $generatorC, count($generator), $shiftC, count($shift), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_shifted_lattice_point_f32: n: whole number; nPoints: whole number; generator: list of whole number; shift: list of float. */
    public static function shiftedLatticePointF32(int $n, int $nPoints, array $generator, array $shift, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $shiftC = Support::input($ffi, 'float', $shift, 'shift');
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_shifted_lattice_point_f32($n, $nPoints, $generatorC, count($generator), $shiftC, count($shift), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_cbc_generator: nPoints: whole number; weights: list of float. */
    public static function cbcGenerator(int $nPoints, array $weights, int $outLen, int $workLen): CbcGeneratorResult
    {
        $ffi = Support::ffi();
        $weightsC = Support::input($ffi, 'double', $weights, 'weights');
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $workC = Support::alloc($ffi, 'double', $workLen, 'work');
        $criterionC = Support::alloc($ffi, 'double', 1, 'criterion');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_cbc_generator($nPoints, $weightsC, count($weights), $outC, $outLen, $workC, $workLen, $criterionC, $detail);
        Support::check($code, $detail);
        return new CbcGeneratorResult(Support::toList($outC, $outLen), $criterionC[0]);
    }

    /** Call rm_qmc_cbc_generator_f32: nPoints: whole number; weights: list of float. */
    public static function cbcGeneratorF32(int $nPoints, array $weights, int $outLen, int $workLen): CbcGeneratorF32Result
    {
        $ffi = Support::ffi();
        $weightsC = Support::input($ffi, 'float', $weights, 'weights');
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $workC = Support::alloc($ffi, 'float', $workLen, 'work');
        $criterionC = Support::alloc($ffi, 'float', 1, 'criterion');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_cbc_generator_f32($nPoints, $weightsC, count($weights), $outC, $outLen, $workC, $workLen, $criterionC, $detail);
        Support::check($code, $detail);
        return new CbcGeneratorF32Result(Support::toList($outC, $outLen), $criterionC[0]);
    }

    /** Call rm_qmc_lattice_criterion: nPoints: whole number; generator: list of whole number; weights: list of float. */
    public static function latticeCriterion(int $nPoints, array $generator, array $weights): float
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $weightsC = Support::input($ffi, 'double', $weights, 'weights');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lattice_criterion($nPoints, $generatorC, count($generator), $weightsC, count($weights), $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_lattice_criterion_f32: nPoints: whole number; generator: list of whole number; weights: list of float. */
    public static function latticeCriterionF32(int $nPoints, array $generator, array $weights): float
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $weightsC = Support::input($ffi, 'float', $weights, 'weights');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_lattice_criterion_f32($nPoints, $generatorC, count($generator), $weightsC, count($weights), $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_embedded_lattice_point: i: whole number; mMax: whole number; generator: list of whole number. */
    public static function embeddedLatticePoint(int $i, int $mMax, array $generator, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_embedded_lattice_point($i, $mMax, $generatorC, count($generator), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_embedded_lattice_point_f32: i: whole number; mMax: whole number; generator: list of whole number. */
    public static function embeddedLatticePointF32(int $i, int $mMax, array $generator, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_embedded_lattice_point_f32($i, $mMax, $generatorC, count($generator), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_embedded_lattice_point_u64: i: whole number; mMax: whole number; generator: list of whole number. */
    public static function embeddedLatticePointU64(int $i, int $mMax, array $generator, int $outLen): array
    {
        $ffi = Support::ffi();
        $generatorC = Support::input($ffi, 'uint64_t', $generator, 'generator');
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_embedded_lattice_point_u64($i, $mMax, $generatorC, count($generator), $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_point: n: whole number. */
    public static function sobolPoint(int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_point($n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_point_f32: n: whole number. */
    public static function sobolPointF32(int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_point_f32($n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_point_u64: n: whole number. */
    public static function sobolPointU64(int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_point_u64($n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_interlaced_sobol_point_u64: n: whole number; alpha: whole number. */
    public static function interlacedSobolPointU64(int $n, int $alpha, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_interlaced_sobol_point_u64($n, $alpha, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_interlaced_sobol_point: n: whole number; alpha: whole number. */
    public static function interlacedSobolPoint(int $n, int $alpha, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_interlaced_sobol_point($n, $alpha, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_interlaced_sobol_point_f32: n: whole number; alpha: whole number. */
    public static function interlacedSobolPointF32(int $n, int $alpha, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_interlaced_sobol_point_f32($n, $alpha, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_table_init: dim: count. */
    public static function sobolTableInit(int $dim): SobolTable
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'rm_qmc_sobol_table', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_table_init($dim, $outC, $detail);
        Support::check($code, $detail);
        return new SobolTable($outC);
    }

    /** Call rm_qmc_sobol_point_u64_with: n: whole number. */
    public static function sobolPointU64With(SobolTable $table, int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'uint64_t', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_point_u64_with($table->handle(), $n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_point_with: n: whole number. */
    public static function sobolPointWith(SobolTable $table, int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_point_with($table->handle(), $n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_point_with_f32: n: whole number. */
    public static function sobolPointWithF32(SobolTable $table, int $n, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_point_with_f32($table->handle(), $n, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_points_with: start: whole number; count: count. */
    public static function sobolPointsWith(SobolTable $table, int $start, int $count, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'double', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_points_with($table->handle(), $start, $count, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_sobol_points_with_f32: start: whole number; count: count. */
    public static function sobolPointsWithF32(SobolTable $table, int $start, int $count, int $outLen): array
    {
        $ffi = Support::ffi();
        $outC = Support::alloc($ffi, 'float', $outLen, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_sobol_points_with_f32($table->handle(), $start, $count, $outC, $outLen, $detail);
        Support::check($code, $detail);
        return Support::toList($outC, $outLen);
    }

    /** Call rm_qmc_l2_star_discrepancy_squared: points: list of float; dim: count. */
    public static function l2StarDiscrepancySquared(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_l2_star_discrepancy_squared($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_l2_star_discrepancy_squared_f32: points: list of float; dim: count. */
    public static function l2StarDiscrepancySquaredF32(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_l2_star_discrepancy_squared_f32($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_centered_discrepancy_squared: points: list of float; dim: count. */
    public static function centeredDiscrepancySquared(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_centered_discrepancy_squared($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_centered_discrepancy_squared_f32: points: list of float; dim: count. */
    public static function centeredDiscrepancySquaredF32(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_centered_discrepancy_squared_f32($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_wrap_around_discrepancy_squared: points: list of float; dim: count. */
    public static function wrapAroundDiscrepancySquared(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_wrap_around_discrepancy_squared($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_wrap_around_discrepancy_squared_f32: points: list of float; dim: count. */
    public static function wrapAroundDiscrepancySquaredF32(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_wrap_around_discrepancy_squared_f32($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_mixture_discrepancy_squared: points: list of float; dim: count. */
    public static function mixtureDiscrepancySquared(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_mixture_discrepancy_squared($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_mixture_discrepancy_squared_f32: points: list of float; dim: count. */
    public static function mixtureDiscrepancySquaredF32(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_mixture_discrepancy_squared_f32($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_symmetric_discrepancy_squared: points: list of float; dim: count. */
    public static function symmetricDiscrepancySquared(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_symmetric_discrepancy_squared($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_symmetric_discrepancy_squared_f32: points: list of float; dim: count. */
    public static function symmetricDiscrepancySquaredF32(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_symmetric_discrepancy_squared_f32($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_unanchored_discrepancy_squared: points: list of float; dim: count. */
    public static function unanchoredDiscrepancySquared(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_unanchored_discrepancy_squared($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_unanchored_discrepancy_squared_f32: points: list of float; dim: count. */
    public static function unanchoredDiscrepancySquaredF32(array $points, int $dim): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_unanchored_discrepancy_squared_f32($pointsC, count($points), $dim, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_weighted_l2_star_discrepancy_squared: points: list of float; dim: count; weights: list of float. */
    public static function weightedL2StarDiscrepancySquared(array $points, int $dim, array $weights): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $weightsC = Support::input($ffi, 'double', $weights, 'weights');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_weighted_l2_star_discrepancy_squared($pointsC, count($points), $dim, $weightsC, count($weights), $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_weighted_l2_star_discrepancy_squared_f32: points: list of float; dim: count; weights: list of float. */
    public static function weightedL2StarDiscrepancySquaredF32(array $points, int $dim, array $weights): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $weightsC = Support::input($ffi, 'float', $weights, 'weights');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_weighted_l2_star_discrepancy_squared_f32($pointsC, count($points), $dim, $weightsC, count($weights), $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_weighted_centered_discrepancy_squared: points: list of float; dim: count; weights: list of float. */
    public static function weightedCenteredDiscrepancySquared(array $points, int $dim, array $weights): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $weightsC = Support::input($ffi, 'double', $weights, 'weights');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_weighted_centered_discrepancy_squared($pointsC, count($points), $dim, $weightsC, count($weights), $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_weighted_centered_discrepancy_squared_f32: points: list of float; dim: count; weights: list of float. */
    public static function weightedCenteredDiscrepancySquaredF32(array $points, int $dim, array $weights): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $weightsC = Support::input($ffi, 'float', $weights, 'weights');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_weighted_centered_discrepancy_squared_f32($pointsC, count($points), $dim, $weightsC, count($weights), $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_star_discrepancy_1d: points: list of float. */
    public static function starDiscrepancy1d(array $points, int $workLen): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $workC = Support::alloc($ffi, 'double', $workLen, 'work');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_star_discrepancy_1d($pointsC, count($points), $workC, $workLen, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_star_discrepancy_1d_f32: points: list of float. */
    public static function starDiscrepancy1dF32(array $points, int $workLen): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $workC = Support::alloc($ffi, 'float', $workLen, 'work');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_star_discrepancy_1d_f32($pointsC, count($points), $workC, $workLen, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_star_discrepancy_2d: points: list of float. */
    public static function starDiscrepancy2d(array $points, int $workLen): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'double', $points, 'points');
        $workC = Support::alloc($ffi, 'double', $workLen, 'work');
        $outC = Support::alloc($ffi, 'double', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_star_discrepancy_2d($pointsC, count($points), $workC, $workLen, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }

    /** Call rm_qmc_star_discrepancy_2d_f32: points: list of float. */
    public static function starDiscrepancy2dF32(array $points, int $workLen): float
    {
        $ffi = Support::ffi();
        $pointsC = Support::input($ffi, 'float', $points, 'points');
        $workC = Support::alloc($ffi, 'float', $workLen, 'work');
        $outC = Support::alloc($ffi, 'float', 1, 'out');
        $detail = Support::detail($ffi);
        $code = $ffi->rm_qmc_star_discrepancy_2d_f32($pointsC, count($points), $workC, $workLen, $outC, $detail);
        Support::check($code, $detail);
        return $outC[0];
    }
}
