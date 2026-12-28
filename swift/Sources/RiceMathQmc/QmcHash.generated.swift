// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_mix64`; throws `QmcError` when the C code is not 0.
    public static func mix64(x: UInt64) throws -> UInt64 {
        var result: UInt64 = 0
        var detail = rm_qmc_error_detail()
        let code: Int32 = rm_qmc_mix64(x, &result, &detail)
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_dimension_seed`; throws `QmcError` when the C code is not 0.
    public static func dimensionSeed(seed: UInt64, j: Int) throws -> UInt64 {
        var result: UInt64 = 0
        var detail = rm_qmc_error_detail()
        try checkCount(j, "j")
        let code: Int32 = rm_qmc_dimension_seed(seed, j, &result, &detail)
        try check(code, detail)
        return result
    }
}
