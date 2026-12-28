// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_hammersley_point`; throws `QmcError` when the C code is not 0.
    public static func hammersleyPoint(i: UInt64, nPoints: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_hammersley_point(i, nPoints, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_hammersley_point_f32`; throws `QmcError` when the C code is not 0.
    public static func hammersleyPoint(i: UInt64, nPoints: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_hammersley_point_f32(i, nPoints, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_halton_points`; throws `QmcError` when the C code is not 0.
    public static func haltonPoints(start: UInt64, dim: Int, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        try checkCount(dim, "dim")
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_halton_points(start, dim, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_halton_points_f32`; throws `QmcError` when the C code is not 0.
    public static func haltonPoints(start: UInt64, dim: Int, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        try checkCount(dim, "dim")
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_halton_points_f32(start, dim, outPtr, outCount, &detail) }
        try check(code, detail)
    }
}
