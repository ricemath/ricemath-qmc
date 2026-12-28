// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_korobov_generator`; throws `QmcError` when the C code is not 0.
    public static func korobovGenerator(a: UInt64, nPoints: UInt64, out: inout [UInt64]) throws {
        var detail = rm_qmc_error_detail()
        let outCount = out.count
        let code: Int32 = withMutableBuffer(&out) { outPtr in rm_qmc_korobov_generator(a, nPoints, outPtr, outCount, &detail) }
        try check(code, detail)
    }

    /// Calls `rm_qmc_lattice_point`; throws `QmcError` when the C code is not 0.
    public static func latticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withMutableBuffer(&out) { outPtr in rm_qmc_lattice_point(n, nPoints, generatorPtr, generatorCount, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_lattice_point_f32`; throws `QmcError` when the C code is not 0.
    public static func latticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withMutableBuffer(&out) { outPtr in rm_qmc_lattice_point_f32(n, nPoints, generatorPtr, generatorCount, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_shifted_lattice_point`; throws `QmcError` when the C code is not 0.
    public static func shiftedLatticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], shift: [Double], out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let shiftCount = shift.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withBuffer(shift) { shiftPtr in withMutableBuffer(&out) { outPtr in rm_qmc_shifted_lattice_point(n, nPoints, generatorPtr, generatorCount, shiftPtr, shiftCount, outPtr, outCount, &detail) } } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_shifted_lattice_point_f32`; throws `QmcError` when the C code is not 0.
    public static func shiftedLatticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], shift: [Float], out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let shiftCount = shift.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withBuffer(shift) { shiftPtr in withMutableBuffer(&out) { outPtr in rm_qmc_shifted_lattice_point_f32(n, nPoints, generatorPtr, generatorCount, shiftPtr, shiftCount, outPtr, outCount, &detail) } } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_cbc_generator`; throws `QmcError` when the C code is not 0.
    public static func cbcGenerator(nPoints: UInt64, weights: [Double], out: inout [UInt64], work: inout [Double]) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let weightsCount = weights.count
        let outCount = out.count
        let workCount = work.count
        let code: Int32 = withBuffer(weights) { weightsPtr in withMutableBuffer(&out) { outPtr in withMutableBuffer(&work) { workPtr in rm_qmc_cbc_generator(nPoints, weightsPtr, weightsCount, outPtr, outCount, workPtr, workCount, &result, &detail) } } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_cbc_generator_f32`; throws `QmcError` when the C code is not 0.
    public static func cbcGenerator(nPoints: UInt64, weights: [Float], out: inout [UInt64], work: inout [Float]) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let weightsCount = weights.count
        let outCount = out.count
        let workCount = work.count
        let code: Int32 = withBuffer(weights) { weightsPtr in withMutableBuffer(&out) { outPtr in withMutableBuffer(&work) { workPtr in rm_qmc_cbc_generator_f32(nPoints, weightsPtr, weightsCount, outPtr, outCount, workPtr, workCount, &result, &detail) } } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_lattice_criterion`; throws `QmcError` when the C code is not 0.
    public static func latticeCriterion(nPoints: UInt64, generator: [UInt64], weights: [Double]) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let weightsCount = weights.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withBuffer(weights) { weightsPtr in rm_qmc_lattice_criterion(nPoints, generatorPtr, generatorCount, weightsPtr, weightsCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_lattice_criterion_f32`; throws `QmcError` when the C code is not 0.
    public static func latticeCriterion(nPoints: UInt64, generator: [UInt64], weights: [Float]) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let weightsCount = weights.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withBuffer(weights) { weightsPtr in rm_qmc_lattice_criterion_f32(nPoints, generatorPtr, generatorCount, weightsPtr, weightsCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_embedded_lattice_point`; throws `QmcError` when the C code is not 0.
    public static func embeddedLatticePoint(i: UInt64, mMax: UInt32, generator: [UInt64], out: inout [Double]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withMutableBuffer(&out) { outPtr in rm_qmc_embedded_lattice_point(i, mMax, generatorPtr, generatorCount, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_embedded_lattice_point_f32`; throws `QmcError` when the C code is not 0.
    public static func embeddedLatticePoint(i: UInt64, mMax: UInt32, generator: [UInt64], out: inout [Float]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withMutableBuffer(&out) { outPtr in rm_qmc_embedded_lattice_point_f32(i, mMax, generatorPtr, generatorCount, outPtr, outCount, &detail) } }
        try check(code, detail)
    }

    /// Calls `rm_qmc_embedded_lattice_point_u64`; throws `QmcError` when the C code is not 0.
    public static func embeddedLatticePointU64(i: UInt64, mMax: UInt32, generator: [UInt64], out: inout [UInt64]) throws {
        var detail = rm_qmc_error_detail()
        let generatorCount = generator.count
        let outCount = out.count
        let code: Int32 = withBuffer(generator) { generatorPtr in withMutableBuffer(&out) { outPtr in rm_qmc_embedded_lattice_point_u64(i, mMax, generatorPtr, generatorCount, outPtr, outCount, &detail) } }
        try check(code, detail)
    }
}
