// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_radical_inverse`; throws `QmcError` when the C code is not 0.
    public static func radicalInverse(n: UInt64, base: UInt32) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_radical_inverse(n, base, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_radical_inverse_f32`; throws `QmcError` when the C code is not 0.
    public static func radicalInverseF32(n: UInt64, base: UInt32) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_radical_inverse_f32(n, base, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_van_der_corput`; throws `QmcError` when the C code is not 0.
    public static func vanDerCorput(n: UInt64) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_van_der_corput(n, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_van_der_corput_f32`; throws `QmcError` when the C code is not 0.
    public static func vanDerCorputF32(n: UInt64) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_van_der_corput_f32(n, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_unit_from_u64`; throws `QmcError` when the C code is not 0.
    public static func unitFromU64(x: UInt64) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_unit_from_u64(x, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_unit_from_u64_f32`; throws `QmcError` when the C code is not 0.
    public static func unitFromU64F32(x: UInt64) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_unit_from_u64_f32(x, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_radical_inverse_exact`; throws `QmcError` when the C code is not 0.
    public static func radicalInverseExact(n: UInt64, base: UInt32) throws -> Fraction {
        var result = rm_qmc_fraction()
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_radical_inverse_exact(n, base, &result, &detail)
        try check(code, detail)
        return Fraction(result)
    }
}
