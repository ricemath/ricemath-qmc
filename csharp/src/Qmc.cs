using System.Runtime.InteropServices;

namespace RiceMath.Qmc;

/// <summary>Quasi-random points and discrepancy measures. Every method throws <see cref="QmcException"/> on rejected input. Methods may run on any thread.</summary>
public static unsafe partial class Qmc
{
    /// <summary>The version text of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? "";

    /// <summary>Calls <c>rm_qmc_radical_inverse</c>.</summary>
    public static double RadicalInverse(ulong n, uint radix)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.RadicalInverse(n, radix, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_radical_inverse_f32</c>.</summary>
    public static float RadicalInverseF32(ulong n, uint radix)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.RadicalInverseF32(n, radix, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_van_der_corput</c>.</summary>
    public static double VanDerCorput(ulong n)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.VanDerCorput(n, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_van_der_corput_f32</c>.</summary>
    public static float VanDerCorputF32(ulong n)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.VanDerCorputF32(n, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_unit_from_u64</c>.</summary>
    public static double UnitFromU64(ulong x)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.UnitFromU64(x, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_unit_from_u64_f32</c>.</summary>
    public static float UnitFromU64F32(ulong x)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.UnitFromU64F32(x, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_radical_inverse_exact</c>.</summary>
    public static Fraction RadicalInverseExact(ulong n, uint radix)
    {
        Fraction result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.RadicalInverseExact(n, radix, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_nth_prime</c>.</summary>
    public static uint NthPrime(ulong j)
    {
        uint result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.NthPrime((nuint)j, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_halton_point</c>.</summary>
    public static void HaltonPoint(ulong n, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.HaltonPoint(n, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_halton_point_f32</c>.</summary>
    public static void HaltonPoint(ulong n, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.HaltonPointF32(n, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_mix64</c>.</summary>
    public static ulong Mix64(ulong x)
    {
        ulong result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.Mix64(x, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_dimension_seed</c>.</summary>
    public static ulong DimensionSeed(ulong seed, ulong j)
    {
        ulong result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.DimensionSeed(seed, (nuint)j, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_owen_van_der_corput</c>.</summary>
    public static double OwenVanDerCorput(ulong n, ulong seed)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.OwenVanDerCorput(n, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_owen_van_der_corput_f32</c>.</summary>
    public static float OwenVanDerCorputF32(ulong n, ulong seed)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.OwenVanDerCorputF32(n, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_owen_scramble_u64</c>.</summary>
    public static ulong OwenScrambleU64(ulong x, ulong seed)
    {
        ulong result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.OwenScrambleU64(x, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_scrambled_radical_inverse</c>.</summary>
    public static double ScrambledRadicalInverse(ulong n, uint radix, ulong seed)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.ScrambledRadicalInverse(n, radix, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_scrambled_radical_inverse_f32</c>.</summary>
    public static float ScrambledRadicalInverseF32(ulong n, uint radix, ulong seed)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.ScrambledRadicalInverseF32(n, radix, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_scrambled_halton_point</c>.</summary>
    public static void ScrambledHaltonPoint(ulong n, ulong seed, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.ScrambledHaltonPoint(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_scrambled_halton_point_f32</c>.</summary>
    public static void ScrambledHaltonPoint(ulong n, ulong seed, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.ScrambledHaltonPointF32(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_leaped_halton_point</c>.</summary>
    public static void LeapedHaltonPoint(ulong n, ulong leap, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.LeapedHaltonPoint(n, leap, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_leaped_halton_point_f32</c>.</summary>
    public static void LeapedHaltonPoint(ulong n, ulong leap, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.LeapedHaltonPointF32(n, leap, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_permuted_radical_inverse</c>.</summary>
    public static double PermutedRadicalInverse(ulong n, uint radix, ulong seed)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.PermutedRadicalInverse(n, radix, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_permuted_radical_inverse_f32</c>.</summary>
    public static float PermutedRadicalInverseF32(ulong n, uint radix, ulong seed)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            status = Native.PermutedRadicalInverseF32(n, radix, seed, &result, &detail);
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_permuted_halton_point</c>.</summary>
    public static void PermutedHaltonPoint(ulong n, ulong seed, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.PermutedHaltonPoint(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_permuted_halton_point_f32</c>.</summary>
    public static void PermutedHaltonPoint(ulong n, ulong seed, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.PermutedHaltonPointF32(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_owen_sobol_point</c>.</summary>
    public static void OwenSobolPoint(ulong n, ulong seed, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.OwenSobolPoint(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_owen_sobol_point_f32</c>.</summary>
    public static void OwenSobolPoint(ulong n, ulong seed, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.OwenSobolPointF32(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_digital_shift_sobol_point</c>.</summary>
    public static void DigitalShiftSobolPoint(ulong n, ulong seed, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.DigitalShiftSobolPoint(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_digital_shift_sobol_point_f32</c>.</summary>
    public static void DigitalShiftSobolPoint(ulong n, ulong seed, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.DigitalShiftSobolPointF32(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_lms_sobol_point_u64</c>.</summary>
    public static void LmsSobolPointU64(ulong n, ulong seed, Span<ulong> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { status = Native.LmsSobolPointU64(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_lms_sobol_point</c>.</summary>
    public static void LmsSobolPoint(ulong n, ulong seed, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.LmsSobolPoint(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_lms_sobol_point_f32</c>.</summary>
    public static void LmsSobolPoint(ulong n, ulong seed, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.LmsSobolPointF32(n, seed, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_hammersley_point</c>.</summary>
    public static void HammersleyPoint(ulong i, ulong nPoints, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.HammersleyPoint(i, nPoints, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_hammersley_point_f32</c>.</summary>
    public static void HammersleyPoint(ulong i, ulong nPoints, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.HammersleyPointF32(i, nPoints, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_halton_points</c>.</summary>
    public static void HaltonPoints(ulong start, ulong dim, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.HaltonPoints(start, (nuint)dim, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_halton_points_f32</c>.</summary>
    public static void HaltonPoints(ulong start, ulong dim, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.HaltonPointsF32(start, (nuint)dim, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_korobov_generator</c>.</summary>
    public static void KorobovGenerator(ulong a, ulong nPoints, Span<ulong> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { status = Native.KorobovGenerator(a, nPoints, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_lattice_point</c>.</summary>
    public static void LatticePoint(ulong n, ulong nPoints, ReadOnlySpan<ulong> generator, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.LatticePoint(n, nPoints, p_generator, (nuint)generator.Length, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_lattice_point_f32</c>.</summary>
    public static void LatticePoint(ulong n, ulong nPoints, ReadOnlySpan<ulong> generator, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.LatticePointF32(n, nPoints, p_generator, (nuint)generator.Length, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_shifted_lattice_point</c>.</summary>
    public static void ShiftedLatticePoint(ulong n, ulong nPoints, ReadOnlySpan<ulong> generator, ReadOnlySpan<double> shift, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { fixed (double* p_shift = &MemoryMarshal.GetReference(shift)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.ShiftedLatticePoint(n, nPoints, p_generator, (nuint)generator.Length, p_shift, (nuint)shift.Length, p_output, (nuint)output.Length, &detail); } } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_shifted_lattice_point_f32</c>.</summary>
    public static void ShiftedLatticePoint(ulong n, ulong nPoints, ReadOnlySpan<ulong> generator, ReadOnlySpan<float> shift, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { fixed (float* p_shift = &MemoryMarshal.GetReference(shift)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.ShiftedLatticePointF32(n, nPoints, p_generator, (nuint)generator.Length, p_shift, (nuint)shift.Length, p_output, (nuint)output.Length, &detail); } } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_cbc_generator</c>.</summary>
    public static double CbcGenerator(ulong nPoints, ReadOnlySpan<double> weights, Span<ulong> output, Span<double> work)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_work = &MemoryMarshal.GetReference(work)) { fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { fixed (double* p_weights = &MemoryMarshal.GetReference(weights)) { status = Native.CbcGenerator(nPoints, p_weights, (nuint)weights.Length, p_output, (nuint)output.Length, p_work, (nuint)work.Length, &result, &detail); } } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_cbc_generator_f32</c>.</summary>
    public static float CbcGenerator(ulong nPoints, ReadOnlySpan<float> weights, Span<ulong> output, Span<float> work)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_work = &MemoryMarshal.GetReference(work)) { fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { fixed (float* p_weights = &MemoryMarshal.GetReference(weights)) { status = Native.CbcGeneratorF32(nPoints, p_weights, (nuint)weights.Length, p_output, (nuint)output.Length, p_work, (nuint)work.Length, &result, &detail); } } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_lattice_criterion</c>.</summary>
    public static double LatticeCriterion(ulong nPoints, ReadOnlySpan<ulong> generator, ReadOnlySpan<double> weights)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_weights = &MemoryMarshal.GetReference(weights)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.LatticeCriterion(nPoints, p_generator, (nuint)generator.Length, p_weights, (nuint)weights.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_lattice_criterion_f32</c>.</summary>
    public static float LatticeCriterion(ulong nPoints, ReadOnlySpan<ulong> generator, ReadOnlySpan<float> weights)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_weights = &MemoryMarshal.GetReference(weights)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.LatticeCriterionF32(nPoints, p_generator, (nuint)generator.Length, p_weights, (nuint)weights.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_embedded_lattice_point</c>.</summary>
    public static void EmbeddedLatticePoint(ulong i, uint mMax, ReadOnlySpan<ulong> generator, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.EmbeddedLatticePoint(i, mMax, p_generator, (nuint)generator.Length, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_embedded_lattice_point_f32</c>.</summary>
    public static void EmbeddedLatticePoint(ulong i, uint mMax, ReadOnlySpan<ulong> generator, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.EmbeddedLatticePointF32(i, mMax, p_generator, (nuint)generator.Length, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_embedded_lattice_point_u64</c>.</summary>
    public static void EmbeddedLatticePointU64(ulong i, uint mMax, ReadOnlySpan<ulong> generator, Span<ulong> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_generator = &MemoryMarshal.GetReference(generator)) { status = Native.EmbeddedLatticePointU64(i, mMax, p_generator, (nuint)generator.Length, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_point</c>.</summary>
    public static void SobolPoint(ulong n, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.SobolPoint(n, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_point_f32</c>.</summary>
    public static void SobolPoint(ulong n, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.SobolPointF32(n, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_point_u64</c>.</summary>
    public static void SobolPointU64(ulong n, Span<ulong> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { status = Native.SobolPointU64(n, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_interlaced_sobol_point_u64</c>.</summary>
    public static void InterlacedSobolPointU64(ulong n, uint alpha, Span<ulong> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { status = Native.InterlacedSobolPointU64(n, alpha, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_interlaced_sobol_point</c>.</summary>
    public static void InterlacedSobolPoint(ulong n, uint alpha, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { status = Native.InterlacedSobolPoint(n, alpha, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_interlaced_sobol_point_f32</c>.</summary>
    public static void InterlacedSobolPoint(ulong n, uint alpha, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { status = Native.InterlacedSobolPointF32(n, alpha, p_output, (nuint)output.Length, &detail); }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_table_init</c>.</summary>
    public static SobolTable SobolTableInit(ulong dim)
    {
        var result = new SobolTable();
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_result = result.Storage) { status = Native.SobolTableInit((nuint)dim, p_result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_sobol_point_u64_with</c>.</summary>
    public static void SobolPointU64With(SobolTable table, ulong n, Span<ulong> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (ulong* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_table = table.Storage) { status = Native.SobolPointU64With(p_table, n, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_point_with</c>.</summary>
    public static void SobolPointWith(SobolTable table, ulong n, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_table = table.Storage) { status = Native.SobolPointWith(p_table, n, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_point_with_f32</c>.</summary>
    public static void SobolPointWith(SobolTable table, ulong n, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_table = table.Storage) { status = Native.SobolPointWithF32(p_table, n, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_points_with</c>.</summary>
    public static void SobolPointsWith(SobolTable table, ulong start, ulong count, Span<double> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_table = table.Storage) { status = Native.SobolPointsWith(p_table, start, (nuint)count, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_sobol_points_with_f32</c>.</summary>
    public static void SobolPointsWith(SobolTable table, ulong start, ulong count, Span<float> output)
    {
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_output = &MemoryMarshal.GetReference(output)) { fixed (ulong* p_table = table.Storage) { status = Native.SobolPointsWithF32(p_table, start, (nuint)count, p_output, (nuint)output.Length, &detail); } }
        }
        unsafe { Check(status, &detail); }
    }

    /// <summary>Calls <c>rm_qmc_l2_star_discrepancy_squared</c>.</summary>
    public static double L2StarDiscrepancySquared(ReadOnlySpan<double> points, ulong dim)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.L2StarDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_l2_star_discrepancy_squared_f32</c>.</summary>
    public static float L2StarDiscrepancySquared(ReadOnlySpan<float> points, ulong dim)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.L2StarDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_centered_discrepancy_squared</c>.</summary>
    public static double CenteredDiscrepancySquared(ReadOnlySpan<double> points, ulong dim)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.CenteredDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_centered_discrepancy_squared_f32</c>.</summary>
    public static float CenteredDiscrepancySquared(ReadOnlySpan<float> points, ulong dim)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.CenteredDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_wrap_around_discrepancy_squared</c>.</summary>
    public static double WrapAroundDiscrepancySquared(ReadOnlySpan<double> points, ulong dim)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.WrapAroundDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_wrap_around_discrepancy_squared_f32</c>.</summary>
    public static float WrapAroundDiscrepancySquared(ReadOnlySpan<float> points, ulong dim)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.WrapAroundDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_mixture_discrepancy_squared</c>.</summary>
    public static double MixtureDiscrepancySquared(ReadOnlySpan<double> points, ulong dim)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.MixtureDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_mixture_discrepancy_squared_f32</c>.</summary>
    public static float MixtureDiscrepancySquared(ReadOnlySpan<float> points, ulong dim)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.MixtureDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_symmetric_discrepancy_squared</c>.</summary>
    public static double SymmetricDiscrepancySquared(ReadOnlySpan<double> points, ulong dim)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.SymmetricDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_symmetric_discrepancy_squared_f32</c>.</summary>
    public static float SymmetricDiscrepancySquared(ReadOnlySpan<float> points, ulong dim)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.SymmetricDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_unanchored_discrepancy_squared</c>.</summary>
    public static double UnanchoredDiscrepancySquared(ReadOnlySpan<double> points, ulong dim)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.UnanchoredDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_unanchored_discrepancy_squared_f32</c>.</summary>
    public static float UnanchoredDiscrepancySquared(ReadOnlySpan<float> points, ulong dim)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.UnanchoredDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, &result, &detail); }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_weighted_l2_star_discrepancy_squared</c>.</summary>
    public static double WeightedL2StarDiscrepancySquared(ReadOnlySpan<double> points, ulong dim, ReadOnlySpan<double> weights)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_weights = &MemoryMarshal.GetReference(weights)) { fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.WeightedL2StarDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, p_weights, (nuint)weights.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_weighted_l2_star_discrepancy_squared_f32</c>.</summary>
    public static float WeightedL2StarDiscrepancySquared(ReadOnlySpan<float> points, ulong dim, ReadOnlySpan<float> weights)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_weights = &MemoryMarshal.GetReference(weights)) { fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.WeightedL2StarDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, p_weights, (nuint)weights.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_weighted_centered_discrepancy_squared</c>.</summary>
    public static double WeightedCenteredDiscrepancySquared(ReadOnlySpan<double> points, ulong dim, ReadOnlySpan<double> weights)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_weights = &MemoryMarshal.GetReference(weights)) { fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.WeightedCenteredDiscrepancySquared(p_points, (nuint)points.Length, (nuint)dim, p_weights, (nuint)weights.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_weighted_centered_discrepancy_squared_f32</c>.</summary>
    public static float WeightedCenteredDiscrepancySquared(ReadOnlySpan<float> points, ulong dim, ReadOnlySpan<float> weights)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_weights = &MemoryMarshal.GetReference(weights)) { fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.WeightedCenteredDiscrepancySquaredF32(p_points, (nuint)points.Length, (nuint)dim, p_weights, (nuint)weights.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_star_discrepancy_1d</c>.</summary>
    public static double StarDiscrepancy1d(ReadOnlySpan<double> points, Span<double> work)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_work = &MemoryMarshal.GetReference(work)) { fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.StarDiscrepancy1d(p_points, (nuint)points.Length, p_work, (nuint)work.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_star_discrepancy_1d_f32</c>.</summary>
    public static float StarDiscrepancy1d(ReadOnlySpan<float> points, Span<float> work)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_work = &MemoryMarshal.GetReference(work)) { fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.StarDiscrepancy1dF32(p_points, (nuint)points.Length, p_work, (nuint)work.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_star_discrepancy_2d</c>.</summary>
    public static double StarDiscrepancy2d(ReadOnlySpan<double> points, Span<double> work)
    {
        double result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (double* p_work = &MemoryMarshal.GetReference(work)) { fixed (double* p_points = &MemoryMarshal.GetReference(points)) { status = Native.StarDiscrepancy2d(p_points, (nuint)points.Length, p_work, (nuint)work.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }

    /// <summary>Calls <c>rm_qmc_star_discrepancy_2d_f32</c>.</summary>
    public static float StarDiscrepancy2d(ReadOnlySpan<float> points, Span<float> work)
    {
        float result = default;
        var detail = default(Detail);
        int status;
        unsafe
        {
            fixed (float* p_work = &MemoryMarshal.GetReference(work)) { fixed (float* p_points = &MemoryMarshal.GetReference(points)) { status = Native.StarDiscrepancy2dF32(p_points, (nuint)points.Length, p_work, (nuint)work.Length, &result, &detail); } }
        }
        unsafe { Check(status, &detail); }
        return result;
    }
}
