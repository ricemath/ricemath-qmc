// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_scrambled_radical_inverse`; throws `QmcError` when the C code is not 0.
    public static func scrambledRadicalInverse(n: UInt64, base: UInt32, seed: UInt64) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_scrambled_radical_inverse(n, base, seed, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_scrambled_radical_inverse_f32`; throws `QmcError` when the C code is not 0.
    public static func scrambledRadicalInverseF32(n: UInt64, base: UInt32, seed: UInt64) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_scrambled_radical_inverse_f32(n, base, seed, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_scrambled_halton_point`; throws `QmcError` when the C code is not 0.
    public static func scrambledHaltonPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_scrambled_halton_point(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_scrambled_halton_point_f32`; throws `QmcError` when the C code is not 0.
    public static func scrambledHaltonPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_scrambled_halton_point_f32(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_leaped_halton_point`; throws `QmcError` when the C code is not 0.
    public static func leapedHaltonPoint(n: UInt64, leap: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_leaped_halton_point(n, leap, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_leaped_halton_point_f32`; throws `QmcError` when the C code is not 0.
    public static func leapedHaltonPoint(n: UInt64, leap: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_leaped_halton_point_f32(n, leap, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_permuted_radical_inverse`; throws `QmcError` when the C code is not 0.
    public static func permutedRadicalInverse(n: UInt64, base: UInt32, seed: UInt64) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_permuted_radical_inverse(n, base, seed, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_permuted_radical_inverse_f32`; throws `QmcError` when the C code is not 0.
    public static func permutedRadicalInverseF32(n: UInt64, base: UInt32, seed: UInt64) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_permuted_radical_inverse_f32(n, base, seed, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_permuted_halton_point`; throws `QmcError` when the C code is not 0.
    public static func permutedHaltonPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_permuted_halton_point(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_permuted_halton_point_f32`; throws `QmcError` when the C code is not 0.
    public static func permutedHaltonPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_permuted_halton_point_f32(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }
}
