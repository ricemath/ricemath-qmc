// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_l2_star_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func l2StarDiscrepancySquared(points: [Double], dim: Int) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_l2_star_discrepancy_squared(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_l2_star_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func l2StarDiscrepancySquared(points: [Float], dim: Int) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_l2_star_discrepancy_squared_f32(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_centered_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func centeredDiscrepancySquared(points: [Double], dim: Int) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_centered_discrepancy_squared(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_centered_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func centeredDiscrepancySquared(points: [Float], dim: Int) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_centered_discrepancy_squared_f32(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_wrap_around_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func wrapAroundDiscrepancySquared(points: [Double], dim: Int) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_wrap_around_discrepancy_squared(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_wrap_around_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func wrapAroundDiscrepancySquared(points: [Float], dim: Int) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_wrap_around_discrepancy_squared_f32(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_mixture_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func mixtureDiscrepancySquared(points: [Double], dim: Int) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_mixture_discrepancy_squared(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_mixture_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func mixtureDiscrepancySquared(points: [Float], dim: Int) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_mixture_discrepancy_squared_f32(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_symmetric_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func symmetricDiscrepancySquared(points: [Double], dim: Int) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_symmetric_discrepancy_squared(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_symmetric_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func symmetricDiscrepancySquared(points: [Float], dim: Int) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_symmetric_discrepancy_squared_f32(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_unanchored_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func unanchoredDiscrepancySquared(points: [Double], dim: Int) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_unanchored_discrepancy_squared(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_unanchored_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func unanchoredDiscrepancySquared(points: [Float], dim: Int) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let code: Int32 = withBuffer(points) { pointsPtr in rm_qmc_unanchored_discrepancy_squared_f32(pointsPtr, pointsCount, dim, &result, &detail) }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_weighted_l2_star_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func weightedL2StarDiscrepancySquared(points: [Double], dim: Int, weights: [Double]) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let weightsCount = weights.count
        let code: Int32 = withBuffer(points) { pointsPtr in withBuffer(weights) { weightsPtr in rm_qmc_weighted_l2_star_discrepancy_squared(pointsPtr, pointsCount, dim, weightsPtr, weightsCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_weighted_l2_star_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func weightedL2StarDiscrepancySquared(points: [Float], dim: Int, weights: [Float]) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let weightsCount = weights.count
        let code: Int32 = withBuffer(points) { pointsPtr in withBuffer(weights) { weightsPtr in rm_qmc_weighted_l2_star_discrepancy_squared_f32(pointsPtr, pointsCount, dim, weightsPtr, weightsCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_weighted_centered_discrepancy_squared`; throws `QmcError` when the C code is not 0.
    public static func weightedCenteredDiscrepancySquared(points: [Double], dim: Int, weights: [Double]) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let weightsCount = weights.count
        let code: Int32 = withBuffer(points) { pointsPtr in withBuffer(weights) { weightsPtr in rm_qmc_weighted_centered_discrepancy_squared(pointsPtr, pointsCount, dim, weightsPtr, weightsCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_weighted_centered_discrepancy_squared_f32`; throws `QmcError` when the C code is not 0.
    public static func weightedCenteredDiscrepancySquared(points: [Float], dim: Int, weights: [Float]) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        try checkCount(dim, "dim")
        let weightsCount = weights.count
        let code: Int32 = withBuffer(points) { pointsPtr in withBuffer(weights) { weightsPtr in rm_qmc_weighted_centered_discrepancy_squared_f32(pointsPtr, pointsCount, dim, weightsPtr, weightsCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_star_discrepancy_1d`; throws `QmcError` when the C code is not 0.
    public static func starDiscrepancy1d(points: [Double], work: inout [Double]) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        let workCount = work.count
        let code: Int32 = withBuffer(points) { pointsPtr in withMutableBuffer(&work) { workPtr in rm_qmc_star_discrepancy_1d(pointsPtr, pointsCount, workPtr, workCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_star_discrepancy_1d_f32`; throws `QmcError` when the C code is not 0.
    public static func starDiscrepancy1d(points: [Float], work: inout [Float]) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        let workCount = work.count
        let code: Int32 = withBuffer(points) { pointsPtr in withMutableBuffer(&work) { workPtr in rm_qmc_star_discrepancy_1d_f32(pointsPtr, pointsCount, workPtr, workCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_star_discrepancy_2d`; throws `QmcError` when the C code is not 0.
    public static func starDiscrepancy2d(points: [Double], work: inout [Double]) throws -> Double {
        var result: Double = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        let workCount = work.count
        let code: Int32 = withBuffer(points) { pointsPtr in withMutableBuffer(&work) { workPtr in rm_qmc_star_discrepancy_2d(pointsPtr, pointsCount, workPtr, workCount, &result, &detail) } }
        try check(code, detail)
        return result
    }

    /// Calls `rm_qmc_star_discrepancy_2d_f32`; throws `QmcError` when the C code is not 0.
    public static func starDiscrepancy2d(points: [Float], work: inout [Float]) throws -> Float {
        var result: Float = 0
        var detail = rm_qmc_error_detail()
        let pointsCount = points.count
        let workCount = work.count
        let code: Int32 = withBuffer(points) { pointsPtr in withMutableBuffer(&work) { workPtr in rm_qmc_star_discrepancy_2d_f32(pointsPtr, pointsCount, workPtr, workCount, &result, &detail) } }
        try check(code, detail)
        return result
    }
}
