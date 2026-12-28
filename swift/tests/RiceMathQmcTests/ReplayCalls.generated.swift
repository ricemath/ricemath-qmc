// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.

import RiceMathQmc

func replayDouble(_ name: String, _ a: [UInt64]) throws -> [UInt64] {
    var values: [UInt64] = []
    switch name {
    case "radical_inverse":
            let returned = try Qmc.radicalInverse(n: a[0], base: UInt32(try number(a, 1)))
            emitFloats([returned], &values)
    case "van_der_corput":
            let returned = try Qmc.vanDerCorput(n: a[0])
            emitFloats([returned], &values)
    case "unit_from_u64":
            let returned = try Qmc.unitFromU64(x: a[0])
            emitFloats([returned], &values)
    case "owen_van_der_corput":
            let returned = try Qmc.owenVanDerCorput(n: a[0], seed: a[1])
            emitFloats([returned], &values)
    case "nth_prime":
            let returned = try Qmc.nthPrime(j: try number(a, 0))
            emitFloats([Double(returned)], &values)
    case "mix64":
            let returned = try Qmc.mix64(x: a[0])
            values.append(returned)
    case "dimension_seed":
            let returned = try Qmc.dimensionSeed(seed: a[0], j: try number(a, 1))
            values.append(returned)
    case "owen_scramble_u64":
            let returned = try Qmc.owenScrambleU64(x: a[0], seed: a[1])
            values.append(returned)
    case "halton_point":
            let outSize = try number(a, 1)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.haltonPoint(n: a[0], out: &out)
            emitFloats(out, &values)
    case "scrambled_radical_inverse":
            let returned = try Qmc.scrambledRadicalInverse(n: a[0], base: UInt32(try number(a, 1)), seed: a[2])
            emitFloats([returned], &values)
    case "scrambled_halton_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.scrambledHaltonPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "leaped_halton_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.leapedHaltonPoint(n: a[0], leap: a[1], out: &out)
            emitFloats(out, &values)
    case "owen_sobol_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.owenSobolPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "hammersley_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.hammersleyPoint(i: a[0], nPoints: a[1], out: &out)
            emitFloats(out, &values)
    case "halton_points":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.haltonPoints(start: a[0], dim: try number(a, 1), out: &out)
            emitFloats(out, &values)
    case "korobov_generator":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.korobovGenerator(a: a[0], nPoints: a[1], out: &out)
            emitWords(out, &values)
    case "lattice_point":
            let generatorStart = 3
            let generatorStop = a.count
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.latticePoint(n: a[0], nPoints: a[1], generator: generator, out: &out)
            emitFloats(out, &values)
    case "shifted_lattice_point":
            let generatorLen = try number(a, 3)
            let generatorStart = 4
            let generatorStop = 4 + generatorLen
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let shiftStart = generatorStop
            let shiftStop = a.count
            let shift = (shiftStart..<shiftStop).map { i in Double(Double(bitPattern: a[i])) }
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.shiftedLatticePoint(n: a[0], nPoints: a[1], generator: generator, shift: shift, out: &out)
            emitFloats(out, &values)
    case "sobol_point":
            let outSize = try number(a, 1)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.sobolPoint(n: a[0], out: &out)
            emitFloats(out, &values)
    case "sobol_point_u64":
            let outSize = try number(a, 1)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.sobolPointU64(n: a[0], out: &out)
            emitWords(out, &values)
    case "sobol_point_u64_with":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.sobolPointU64With(table: try SobolTable(dimension: try number(a, 0)), n: a[1], out: &out)
            emitWords(out, &values)
    case "sobol_point_with":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.sobolPointWith(table: try SobolTable(dimension: try number(a, 0)), n: a[1], out: &out)
            emitFloats(out, &values)
    case "sobol_points_with":
            let outSize = try number(a, 3)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.sobolPointsWith(table: try SobolTable(dimension: try number(a, 0)), start: a[1], count: try number(a, 2), out: &out)
            emitFloats(out, &values)
    case "l2_star_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.l2StarDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "centered_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.centeredDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "wrap_around_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.wrapAroundDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "mixture_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.mixtureDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "symmetric_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.symmetricDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "unanchored_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.unanchoredDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "weighted_l2_star_discrepancy_squared":
            let pointsLen = try number(a, 1)
            let pointsStart = 2
            let pointsStop = 2 + pointsLen
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let weightsStart = pointsStop
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.weightedL2StarDiscrepancySquared(points: points, dim: try number(a, 0), weights: weights)
            emitFloats([returned], &values)
    case "weighted_centered_discrepancy_squared":
            let pointsLen = try number(a, 1)
            let pointsStart = 2
            let pointsStop = 2 + pointsLen
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let weightsStart = pointsStop
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.weightedCenteredDiscrepancySquared(points: points, dim: try number(a, 0), weights: weights)
            emitFloats([returned], &values)
    case "star_discrepancy_1d":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let workSize = try number(a, 0)
            var work = [Double](repeating: 0, count: workSize)
            let returned = try Qmc.starDiscrepancy1d(points: points, work: &work)
            emitFloats([returned], &values)
    case "star_discrepancy_2d":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Double(Double(bitPattern: a[i])) }
            let workSize = try number(a, 0)
            var work = [Double](repeating: 0, count: workSize)
            let returned = try Qmc.starDiscrepancy2d(points: points, work: &work)
            emitFloats([returned], &values)
    case "cbc_generator":
            let weightsStart = 3
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Double(Double(bitPattern: a[i])) }
            let outSize = try number(a, 1)
            var out = [UInt64](repeating: 0, count: outSize)
            let workSize = try number(a, 2)
            var work = [Double](repeating: 0, count: workSize)
            let returned = try Qmc.cbcGenerator(nPoints: a[0], weights: weights, out: &out, work: &work)
            emitWords(out, &values)
            emitFloats([returned], &values)
    case "lattice_criterion":
            let generatorLen = try number(a, 1)
            let generatorStart = 2
            let generatorStop = 2 + generatorLen
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let weightsStart = generatorStop
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Double(Double(bitPattern: a[i])) }
            let returned = try Qmc.latticeCriterion(nPoints: a[0], generator: generator, weights: weights)
            emitFloats([returned], &values)
    case "embedded_lattice_point":
            let generatorStart = 3
            let generatorStop = a.count
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.embeddedLatticePoint(i: a[0], mMax: UInt32(try number(a, 1)), generator: generator, out: &out)
            emitFloats(out, &values)
    case "radical_inverse_exact":
            let returned = try Qmc.radicalInverseExact(n: a[0], base: UInt32(try number(a, 1)))
            emitFraction(returned, &values)
    case "embedded_lattice_point_u64":
            let generatorStart = 3
            let generatorStop = a.count
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.embeddedLatticePointU64(i: a[0], mMax: UInt32(try number(a, 1)), generator: generator, out: &out)
            emitWords(out, &values)
    case "permuted_radical_inverse":
            let returned = try Qmc.permutedRadicalInverse(n: a[0], base: UInt32(try number(a, 1)), seed: a[2])
            emitFloats([returned], &values)
    case "permuted_halton_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.permutedHaltonPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "digital_shift_sobol_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.digitalShiftSobolPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "lms_sobol_point_u64":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.lmsSobolPointU64(n: a[0], seed: a[1], out: &out)
            emitWords(out, &values)
    case "lms_sobol_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.lmsSobolPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "interlaced_sobol_point_u64":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.interlacedSobolPointU64(n: a[0], alpha: UInt32(try number(a, 1)), out: &out)
            emitWords(out, &values)
    case "interlaced_sobol_point":
            let outSize = try number(a, 2)
            var out = [Double](repeating: 0, count: outSize)
            try Qmc.interlacedSobolPoint(n: a[0], alpha: UInt32(try number(a, 1)), out: &out)
            emitFloats(out, &values)
    default: throw ReplayError.unmapped(name)
    }
    return values
}

func replayFloat(_ name: String, _ a: [UInt64]) throws -> [UInt64] {
    var values: [UInt64] = []
    switch name {
    case "radical_inverse":
            let returned = try Qmc.radicalInverseF32(n: a[0], base: UInt32(try number(a, 1)))
            emitFloats([returned], &values)
    case "van_der_corput":
            let returned = try Qmc.vanDerCorputF32(n: a[0])
            emitFloats([returned], &values)
    case "unit_from_u64":
            let returned = try Qmc.unitFromU64F32(x: a[0])
            emitFloats([returned], &values)
    case "owen_van_der_corput":
            let returned = try Qmc.owenVanDerCorputF32(n: a[0], seed: a[1])
            emitFloats([returned], &values)
    case "nth_prime":
            let returned = try Qmc.nthPrime(j: try number(a, 0))
            emitFloats([Double(returned)], &values)
    case "mix64":
            let returned = try Qmc.mix64(x: a[0])
            values.append(returned)
    case "dimension_seed":
            let returned = try Qmc.dimensionSeed(seed: a[0], j: try number(a, 1))
            values.append(returned)
    case "owen_scramble_u64":
            let returned = try Qmc.owenScrambleU64(x: a[0], seed: a[1])
            values.append(returned)
    case "halton_point":
            let outSize = try number(a, 1)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.haltonPoint(n: a[0], out: &out)
            emitFloats(out, &values)
    case "scrambled_radical_inverse":
            let returned = try Qmc.scrambledRadicalInverseF32(n: a[0], base: UInt32(try number(a, 1)), seed: a[2])
            emitFloats([returned], &values)
    case "scrambled_halton_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.scrambledHaltonPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "leaped_halton_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.leapedHaltonPoint(n: a[0], leap: a[1], out: &out)
            emitFloats(out, &values)
    case "owen_sobol_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.owenSobolPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "hammersley_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.hammersleyPoint(i: a[0], nPoints: a[1], out: &out)
            emitFloats(out, &values)
    case "halton_points":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.haltonPoints(start: a[0], dim: try number(a, 1), out: &out)
            emitFloats(out, &values)
    case "korobov_generator":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.korobovGenerator(a: a[0], nPoints: a[1], out: &out)
            emitWords(out, &values)
    case "lattice_point":
            let generatorStart = 3
            let generatorStop = a.count
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.latticePoint(n: a[0], nPoints: a[1], generator: generator, out: &out)
            emitFloats(out, &values)
    case "shifted_lattice_point":
            let generatorLen = try number(a, 3)
            let generatorStart = 4
            let generatorStop = 4 + generatorLen
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let shiftStart = generatorStop
            let shiftStop = a.count
            let shift = (shiftStart..<shiftStop).map { i in Float(Double(bitPattern: a[i])) }
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.shiftedLatticePoint(n: a[0], nPoints: a[1], generator: generator, shift: shift, out: &out)
            emitFloats(out, &values)
    case "sobol_point":
            let outSize = try number(a, 1)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.sobolPoint(n: a[0], out: &out)
            emitFloats(out, &values)
    case "sobol_point_u64":
            let outSize = try number(a, 1)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.sobolPointU64(n: a[0], out: &out)
            emitWords(out, &values)
    case "sobol_point_u64_with":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.sobolPointU64With(table: try SobolTable(dimension: try number(a, 0)), n: a[1], out: &out)
            emitWords(out, &values)
    case "sobol_point_with":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.sobolPointWith(table: try SobolTable(dimension: try number(a, 0)), n: a[1], out: &out)
            emitFloats(out, &values)
    case "sobol_points_with":
            let outSize = try number(a, 3)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.sobolPointsWith(table: try SobolTable(dimension: try number(a, 0)), start: a[1], count: try number(a, 2), out: &out)
            emitFloats(out, &values)
    case "l2_star_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.l2StarDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "centered_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.centeredDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "wrap_around_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.wrapAroundDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "mixture_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.mixtureDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "symmetric_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.symmetricDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "unanchored_discrepancy_squared":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.unanchoredDiscrepancySquared(points: points, dim: try number(a, 0))
            emitFloats([returned], &values)
    case "weighted_l2_star_discrepancy_squared":
            let pointsLen = try number(a, 1)
            let pointsStart = 2
            let pointsStop = 2 + pointsLen
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let weightsStart = pointsStop
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.weightedL2StarDiscrepancySquared(points: points, dim: try number(a, 0), weights: weights)
            emitFloats([returned], &values)
    case "weighted_centered_discrepancy_squared":
            let pointsLen = try number(a, 1)
            let pointsStart = 2
            let pointsStop = 2 + pointsLen
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let weightsStart = pointsStop
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.weightedCenteredDiscrepancySquared(points: points, dim: try number(a, 0), weights: weights)
            emitFloats([returned], &values)
    case "star_discrepancy_1d":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let workSize = try number(a, 0)
            var work = [Float](repeating: 0, count: workSize)
            let returned = try Qmc.starDiscrepancy1d(points: points, work: &work)
            emitFloats([returned], &values)
    case "star_discrepancy_2d":
            let pointsStart = 1
            let pointsStop = a.count
            let points = (pointsStart..<pointsStop).map { i in Float(Double(bitPattern: a[i])) }
            let workSize = try number(a, 0)
            var work = [Float](repeating: 0, count: workSize)
            let returned = try Qmc.starDiscrepancy2d(points: points, work: &work)
            emitFloats([returned], &values)
    case "cbc_generator":
            let weightsStart = 3
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Float(Double(bitPattern: a[i])) }
            let outSize = try number(a, 1)
            var out = [UInt64](repeating: 0, count: outSize)
            let workSize = try number(a, 2)
            var work = [Float](repeating: 0, count: workSize)
            let returned = try Qmc.cbcGenerator(nPoints: a[0], weights: weights, out: &out, work: &work)
            emitWords(out, &values)
            emitFloats([returned], &values)
    case "lattice_criterion":
            let generatorLen = try number(a, 1)
            let generatorStart = 2
            let generatorStop = 2 + generatorLen
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let weightsStart = generatorStop
            let weightsStop = a.count
            let weights = (weightsStart..<weightsStop).map { i in Float(Double(bitPattern: a[i])) }
            let returned = try Qmc.latticeCriterion(nPoints: a[0], generator: generator, weights: weights)
            emitFloats([returned], &values)
    case "embedded_lattice_point":
            let generatorStart = 3
            let generatorStop = a.count
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.embeddedLatticePoint(i: a[0], mMax: UInt32(try number(a, 1)), generator: generator, out: &out)
            emitFloats(out, &values)
    case "radical_inverse_exact":
            let returned = try Qmc.radicalInverseExact(n: a[0], base: UInt32(try number(a, 1)))
            emitFraction(returned, &values)
    case "embedded_lattice_point_u64":
            let generatorStart = 3
            let generatorStop = a.count
            let generator = (generatorStart..<generatorStop).map { i in a[i] }
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.embeddedLatticePointU64(i: a[0], mMax: UInt32(try number(a, 1)), generator: generator, out: &out)
            emitWords(out, &values)
    case "permuted_radical_inverse":
            let returned = try Qmc.permutedRadicalInverseF32(n: a[0], base: UInt32(try number(a, 1)), seed: a[2])
            emitFloats([returned], &values)
    case "permuted_halton_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.permutedHaltonPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "digital_shift_sobol_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.digitalShiftSobolPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "lms_sobol_point_u64":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.lmsSobolPointU64(n: a[0], seed: a[1], out: &out)
            emitWords(out, &values)
    case "lms_sobol_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.lmsSobolPoint(n: a[0], seed: a[1], out: &out)
            emitFloats(out, &values)
    case "interlaced_sobol_point_u64":
            let outSize = try number(a, 2)
            var out = [UInt64](repeating: 0, count: outSize)
            try Qmc.interlacedSobolPointU64(n: a[0], alpha: UInt32(try number(a, 1)), out: &out)
            emitWords(out, &values)
    case "interlaced_sobol_point":
            let outSize = try number(a, 2)
            var out = [Float](repeating: 0, count: outSize)
            try Qmc.interlacedSobolPoint(n: a[0], alpha: UInt32(try number(a, 1)), out: &out)
            emitFloats(out, &values)
    default: throw ReplayError.unmapped(name)
    }
    return values
}
