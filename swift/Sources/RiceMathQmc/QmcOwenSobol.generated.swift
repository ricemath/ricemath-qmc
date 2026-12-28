// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_owen_sobol_point`; throws `QmcError` when the C code is not 0.
    public static func owenSobolPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_owen_sobol_point(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_owen_sobol_point_f32`; throws `QmcError` when the C code is not 0.
    public static func owenSobolPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_owen_sobol_point_f32(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_digital_shift_sobol_point`; throws `QmcError` when the C code is not 0.
    public static func digitalShiftSobolPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_digital_shift_sobol_point(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_digital_shift_sobol_point_f32`; throws `QmcError` when the C code is not 0.
    public static func digitalShiftSobolPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_digital_shift_sobol_point_f32(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_lms_sobol_point_u64`; throws `QmcError` when the C code is not 0.
    public static func lmsSobolPointU64(n: UInt64, seed: UInt64, out: inout [UInt64]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_lms_sobol_point_u64(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_lms_sobol_point`; throws `QmcError` when the C code is not 0.
    public static func lmsSobolPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_lms_sobol_point(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_lms_sobol_point_f32`; throws `QmcError` when the C code is not 0.
    public static func lmsSobolPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_lms_sobol_point_f32(n, seed, outPtr, outCount, &detail) }
        try check(code, detail)
    }
}
