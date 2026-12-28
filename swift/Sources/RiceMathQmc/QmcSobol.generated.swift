// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_sobol_point`; throws `QmcError` when the C code is not 0.
    public static func sobolPoint(n: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_sobol_point(n, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_sobol_point_f32`; throws `QmcError` when the C code is not 0.
    public static func sobolPoint(n: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_sobol_point_f32(n, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_sobol_point_u64`; throws `QmcError` when the C code is not 0.
    public static func sobolPointU64(n: UInt64, out: inout [UInt64]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_sobol_point_u64(n, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_interlaced_sobol_point_u64`; throws `QmcError` when the C code is not 0.
    public static func interlacedSobolPointU64(n: UInt64, alpha: UInt32, out: inout [UInt64]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_interlaced_sobol_point_u64(n, alpha, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_interlaced_sobol_point`; throws `QmcError` when the C code is not 0.
    public static func interlacedSobolPoint(n: UInt64, alpha: UInt32, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_interlaced_sobol_point(n, alpha, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_interlaced_sobol_point_f32`; throws `QmcError` when the C code is not 0.
    public static func interlacedSobolPoint(n: UInt64, alpha: UInt32, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_interlaced_sobol_point_f32(n, alpha, outPtr, outCount, &detail) }
        try check(code, detail)
    }
}
