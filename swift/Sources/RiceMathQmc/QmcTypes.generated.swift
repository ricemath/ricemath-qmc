// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_version`: the version text of the C library.
    public static var version: String { String(cString: rm_qmc_version()) }
}

/// Direction numbers for Sobol points, made by `rm_qmc_sobol_table_init`.
public struct SobolTable: Sendable {
    let storage: [UInt64]

    /// Makes a table for `dimension` dimensions (`rm_qmc_sobol_table_init`).
    public init(dimension: Int) throws {
        try checkCount(dimension, "dim")
        var table = rm_qmc_sobol_table()
        var detail = rm_qmc_error_detail()
        let code = rm_qmc_sobol_table_init(dimension, &table, &detail)
        try check(code, detail)
        self.storage = withUnsafeBytes(of: &table) { Array($0.bindMemory(to: UInt64.self)) }
    }

    func withC<R>(_ body: (UnsafePointer<rm_qmc_sobol_table>) -> R) -> R {
        var table = rm_qmc_sobol_table()
        withUnsafeMutableBytes(of: &table) { raw in
            raw.copyMemory(from: storage.withUnsafeBytes { $0 })
        }
        return withUnsafePointer(to: &table) { body($0) }
    }
}
