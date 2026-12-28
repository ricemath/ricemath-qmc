// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_nth_prime`; throws `QmcError` when the C code is not 0.
    public static func nthPrime(j: Int) throws -> UInt32 {
        var result: UInt32 = 0
        var detail = rm_qmc_error_detail()
        try checkCount(j, "j")
        let code: Int32 = rm_qmc_nth_prime(j, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_halton_point`; throws `QmcError` when the C code is not 0.
    public static func haltonPoint(n: UInt64, out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_halton_point(n, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_halton_point_f32`; throws `QmcError` when the C code is not 0.
    public static func haltonPoint(n: UInt64, out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_halton_point_f32(n, outPtr, outCount, &detail) }
        try check(code, detail)
    }
}
