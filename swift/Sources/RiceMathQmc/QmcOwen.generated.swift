// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_owen_van_der_corput`; throws `QmcError` when the C code is not 0.
    public static func owenVanDerCorput(n: UInt64, seed: UInt64) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_owen_van_der_corput(n, seed, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_owen_van_der_corput_f32`; throws `QmcError` when the C code is not 0.
    public static func owenVanDerCorputF32(n: UInt64, seed: UInt64) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_owen_van_der_corput_f32(n, seed, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_owen_scramble_u64`; throws `QmcError` when the C code is not 0.
    public static func owenScrambleU64(x: UInt64, seed: UInt64) throws -> UInt64 {
        var result: UInt64 = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_owen_scramble_u64(x, seed, &result, &detail)
        try check(code, detail)
        return result
    }
}
