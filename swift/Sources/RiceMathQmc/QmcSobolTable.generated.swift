// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_sobol_point_u64_with`; throws `QmcError` when the C code is not 0.
    public static func sobolPointU64With(table: SobolTable, n: UInt64, out: inout [UInt64]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = table.withC { tablePtr in withMutableBuffer(&out) { outPtr in rm_qmc_sobol_point_u64_with(tablePtr, n, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_sobol_point_with`; throws `QmcError` when the C code is not 0.
    public static func sobolPointWith(table: SobolTable, n: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = table.withC { tablePtr in withMutableBuffer(&out) { outPtr in rm_qmc_sobol_point_with(tablePtr, n, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_sobol_point_with_f32`; throws `QmcError` when the C code is not 0.
    public static func sobolPointWith(table: SobolTable, n: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = table.withC { tablePtr in withMutableBuffer(&out) { outPtr in rm_qmc_sobol_point_with_f32(tablePtr, n, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_sobol_points_with`; throws `QmcError` when the C code is not 0.
    public static func sobolPointsWith(table: SobolTable, start: UInt64, count: Int, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        try checkCount(count, "count")
        let outCount = out.count
        let code: Int32 = table.withC { tablePtr in withMutableBuffer(&out) { outPtr in rm_qmc_sobol_points_with(tablePtr, start, count, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_sobol_points_with_f32`; throws `QmcError` when the C code is not 0.
    public static func sobolPointsWith(table: SobolTable, start: UInt64, count: Int, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        try checkCount(count, "count")
        let outCount = out.count
        let code: Int32 = table.withC { tablePtr in withMutableBuffer(&out) { outPtr in rm_qmc_sobol_points_with_f32(tablePtr, start, count, outPtr, outCount, &detail) } }
        try check(code, detail)
    }
}
