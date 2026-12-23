using System.Runtime.InteropServices;

namespace RiceMath.Qmc;

/// <summary>The C error detail record (208 bytes).</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_qmc_capi";

    [LibraryImport(Lib, EntryPoint = "rm_qmc_version")]
    internal static partial IntPtr Version();

    [LibraryImport(Lib, EntryPoint = "rm_qmc_radical_inverse")]
    internal static unsafe partial int RadicalInverse(ulong n, uint radix, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_radical_inverse_f32")]
    internal static unsafe partial int RadicalInverseF32(ulong n, uint radix, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_van_der_corput")]
    internal static unsafe partial int VanDerCorput(ulong n, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_van_der_corput_f32")]
    internal static unsafe partial int VanDerCorputF32(ulong n, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_unit_from_u64")]
    internal static unsafe partial int UnitFromU64(ulong x, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_unit_from_u64_f32")]
    internal static unsafe partial int UnitFromU64F32(ulong x, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_radical_inverse_exact")]
    internal static unsafe partial int RadicalInverseExact(ulong n, uint radix, Fraction* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_nth_prime")]
    internal static unsafe partial int NthPrime(nuint j, uint* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_halton_point")]
    internal static unsafe partial int HaltonPoint(ulong n, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_halton_point_f32")]
    internal static unsafe partial int HaltonPointF32(ulong n, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_mix64")]
    internal static unsafe partial int Mix64(ulong x, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_dimension_seed")]
    internal static unsafe partial int DimensionSeed(ulong seed, nuint j, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_owen_van_der_corput")]
    internal static unsafe partial int OwenVanDerCorput(ulong n, ulong seed, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_owen_van_der_corput_f32")]
    internal static unsafe partial int OwenVanDerCorputF32(ulong n, ulong seed, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_owen_scramble_u64")]
    internal static unsafe partial int OwenScrambleU64(ulong x, ulong seed, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_scrambled_radical_inverse")]
    internal static unsafe partial int ScrambledRadicalInverse(ulong n, uint radix, ulong seed, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_scrambled_radical_inverse_f32")]
    internal static unsafe partial int ScrambledRadicalInverseF32(ulong n, uint radix, ulong seed, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_scrambled_halton_point")]
    internal static unsafe partial int ScrambledHaltonPoint(ulong n, ulong seed, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_scrambled_halton_point_f32")]
    internal static unsafe partial int ScrambledHaltonPointF32(ulong n, ulong seed, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_leaped_halton_point")]
    internal static unsafe partial int LeapedHaltonPoint(ulong n, ulong leap, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_leaped_halton_point_f32")]
    internal static unsafe partial int LeapedHaltonPointF32(ulong n, ulong leap, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_permuted_radical_inverse")]
    internal static unsafe partial int PermutedRadicalInverse(ulong n, uint radix, ulong seed, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_permuted_radical_inverse_f32")]
    internal static unsafe partial int PermutedRadicalInverseF32(ulong n, uint radix, ulong seed, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_permuted_halton_point")]
    internal static unsafe partial int PermutedHaltonPoint(ulong n, ulong seed, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_permuted_halton_point_f32")]
    internal static unsafe partial int PermutedHaltonPointF32(ulong n, ulong seed, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_owen_sobol_point")]
    internal static unsafe partial int OwenSobolPoint(ulong n, ulong seed, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_owen_sobol_point_f32")]
    internal static unsafe partial int OwenSobolPointF32(ulong n, ulong seed, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_digital_shift_sobol_point")]
    internal static unsafe partial int DigitalShiftSobolPoint(ulong n, ulong seed, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_digital_shift_sobol_point_f32")]
    internal static unsafe partial int DigitalShiftSobolPointF32(ulong n, ulong seed, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lms_sobol_point_u64")]
    internal static unsafe partial int LmsSobolPointU64(ulong n, ulong seed, ulong* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lms_sobol_point")]
    internal static unsafe partial int LmsSobolPoint(ulong n, ulong seed, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lms_sobol_point_f32")]
    internal static unsafe partial int LmsSobolPointF32(ulong n, ulong seed, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_hammersley_point")]
    internal static unsafe partial int HammersleyPoint(ulong i, ulong nPoints, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_hammersley_point_f32")]
    internal static unsafe partial int HammersleyPointF32(ulong i, ulong nPoints, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_halton_points")]
    internal static unsafe partial int HaltonPoints(ulong start, nuint dim, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_halton_points_f32")]
    internal static unsafe partial int HaltonPointsF32(ulong start, nuint dim, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_korobov_generator")]
    internal static unsafe partial int KorobovGenerator(ulong a, ulong nPoints, ulong* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lattice_point")]
    internal static unsafe partial int LatticePoint(ulong n, ulong nPoints, ulong* generator, nuint generatorLen, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lattice_point_f32")]
    internal static unsafe partial int LatticePointF32(ulong n, ulong nPoints, ulong* generator, nuint generatorLen, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_shifted_lattice_point")]
    internal static unsafe partial int ShiftedLatticePoint(ulong n, ulong nPoints, ulong* generator, nuint generatorLen, double* shift, nuint shiftLen, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_shifted_lattice_point_f32")]
    internal static unsafe partial int ShiftedLatticePointF32(ulong n, ulong nPoints, ulong* generator, nuint generatorLen, float* shift, nuint shiftLen, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_cbc_generator")]
    internal static unsafe partial int CbcGenerator(ulong nPoints, double* weights, nuint weightsLen, ulong* output, nuint outLen, double* work, nuint workLen, double* criterion, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_cbc_generator_f32")]
    internal static unsafe partial int CbcGeneratorF32(ulong nPoints, float* weights, nuint weightsLen, ulong* output, nuint outLen, float* work, nuint workLen, float* criterion, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lattice_criterion")]
    internal static unsafe partial int LatticeCriterion(ulong nPoints, ulong* generator, nuint generatorLen, double* weights, nuint weightsLen, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_lattice_criterion_f32")]
    internal static unsafe partial int LatticeCriterionF32(ulong nPoints, ulong* generator, nuint generatorLen, float* weights, nuint weightsLen, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_embedded_lattice_point")]
    internal static unsafe partial int EmbeddedLatticePoint(ulong i, uint mMax, ulong* generator, nuint generatorLen, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_embedded_lattice_point_f32")]
    internal static unsafe partial int EmbeddedLatticePointF32(ulong i, uint mMax, ulong* generator, nuint generatorLen, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_embedded_lattice_point_u64")]
    internal static unsafe partial int EmbeddedLatticePointU64(ulong i, uint mMax, ulong* generator, nuint generatorLen, ulong* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_point")]
    internal static unsafe partial int SobolPoint(ulong n, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_point_f32")]
    internal static unsafe partial int SobolPointF32(ulong n, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_point_u64")]
    internal static unsafe partial int SobolPointU64(ulong n, ulong* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_interlaced_sobol_point_u64")]
    internal static unsafe partial int InterlacedSobolPointU64(ulong n, uint alpha, ulong* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_interlaced_sobol_point")]
    internal static unsafe partial int InterlacedSobolPoint(ulong n, uint alpha, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_interlaced_sobol_point_f32")]
    internal static unsafe partial int InterlacedSobolPointF32(ulong n, uint alpha, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_table_init")]
    internal static unsafe partial int SobolTableInit(nuint dim, ulong* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_point_u64_with")]
    internal static unsafe partial int SobolPointU64With(ulong* table, ulong n, ulong* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_point_with")]
    internal static unsafe partial int SobolPointWith(ulong* table, ulong n, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_point_with_f32")]
    internal static unsafe partial int SobolPointWithF32(ulong* table, ulong n, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_points_with")]
    internal static unsafe partial int SobolPointsWith(ulong* table, ulong start, nuint count, double* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_sobol_points_with_f32")]
    internal static unsafe partial int SobolPointsWithF32(ulong* table, ulong start, nuint count, float* output, nuint outLen, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_l2_star_discrepancy_squared")]
    internal static unsafe partial int L2StarDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_l2_star_discrepancy_squared_f32")]
    internal static unsafe partial int L2StarDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_centered_discrepancy_squared")]
    internal static unsafe partial int CenteredDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_centered_discrepancy_squared_f32")]
    internal static unsafe partial int CenteredDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_wrap_around_discrepancy_squared")]
    internal static unsafe partial int WrapAroundDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_wrap_around_discrepancy_squared_f32")]
    internal static unsafe partial int WrapAroundDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_mixture_discrepancy_squared")]
    internal static unsafe partial int MixtureDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_mixture_discrepancy_squared_f32")]
    internal static unsafe partial int MixtureDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_symmetric_discrepancy_squared")]
    internal static unsafe partial int SymmetricDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_symmetric_discrepancy_squared_f32")]
    internal static unsafe partial int SymmetricDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_unanchored_discrepancy_squared")]
    internal static unsafe partial int UnanchoredDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_unanchored_discrepancy_squared_f32")]
    internal static unsafe partial int UnanchoredDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_weighted_l2_star_discrepancy_squared")]
    internal static unsafe partial int WeightedL2StarDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* weights, nuint weightsLen, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_weighted_l2_star_discrepancy_squared_f32")]
    internal static unsafe partial int WeightedL2StarDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* weights, nuint weightsLen, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_weighted_centered_discrepancy_squared")]
    internal static unsafe partial int WeightedCenteredDiscrepancySquared(double* points, nuint pointsLen, nuint dim, double* weights, nuint weightsLen, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_weighted_centered_discrepancy_squared_f32")]
    internal static unsafe partial int WeightedCenteredDiscrepancySquaredF32(float* points, nuint pointsLen, nuint dim, float* weights, nuint weightsLen, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_star_discrepancy_1d")]
    internal static unsafe partial int StarDiscrepancy1d(double* points, nuint pointsLen, double* work, nuint workLen, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_star_discrepancy_1d_f32")]
    internal static unsafe partial int StarDiscrepancy1dF32(float* points, nuint pointsLen, float* work, nuint workLen, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_star_discrepancy_2d")]
    internal static unsafe partial int StarDiscrepancy2d(double* points, nuint pointsLen, double* work, nuint workLen, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_qmc_star_discrepancy_2d_f32")]
    internal static unsafe partial int StarDiscrepancy2dF32(float* points, nuint pointsLen, float* work, nuint workLen, float* output, Detail* detail);
}
