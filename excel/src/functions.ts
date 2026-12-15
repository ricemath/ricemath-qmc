import { call, checkInteger, engine, numError } from "./engine.ts";

const MAX_DIM = 4294967295;

/** A range, row by row, as one list of numbers. */
function flat(range: number[][]): number[] {
  return range.flat();
}

/**
 * Weighted L2 star discrepancy, squared.
 * @customfunction WEIGHTED_L2_STAR_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @param weights Weight per coordinate, finite and not negative (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function WEIGHTED_L2_STAR_DISCREPANCY_SQUARED(
  points: number[][],
  dim: number,
  weights: number[][],
): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.weightedL2StarDiscrepancySquared(d, flat(points), flat(weights)));
}

/**
 * Weighted centered discrepancy, squared.
 * @customfunction WEIGHTED_CENTERED_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @param weights Weight per coordinate, finite and not negative (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function WEIGHTED_CENTERED_DISCREPANCY_SQUARED(
  points: number[][],
  dim: number,
  weights: number[][],
): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() =>
    engine().f64.weightedCenteredDiscrepancySquared(d, flat(points), flat(weights)),
  );
}

/**
 * Symmetric L2 discrepancy, squared.
 * @customfunction SYMMETRIC_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function SYMMETRIC_DISCREPANCY_SQUARED(points: number[][], dim: number): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.symmetricDiscrepancySquared(d, flat(points)));
}

/**
 * Unanchored L2 discrepancy, squared.
 * @customfunction UNANCHORED_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function UNANCHORED_DISCREPANCY_SQUARED(points: number[][], dim: number): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.unanchoredDiscrepancySquared(d, flat(points)));
}

/** An unsigned 64-bit input: a whole number up to 2^53, or digit text for larger values. */
export type U64In = number | string;
const MAX_U64 = 18446744073709551615n;

/** Check an unsigned 64-bit input; throw `#NUM!` naming the input. */
function u64(input: string, value: U64In): bigint {
  if (typeof value === "string" && /^\d{1,20}$/.test(value) && BigInt(value) <= MAX_U64) {
    return BigInt(value);
  }
  if (typeof value === "number") {
    return BigInt(checkInteger(input, value, 0, Number.MAX_SAFE_INTEGER));
  }
  throw numError(input);
}

/** A range of unsigned 64-bit inputs, row by row. */
function u64s(input: string, range: U64In[][]): bigint[] {
  return range.flat().map((x) => u64(input, x));
}

/** An unsigned 64-bit result: a number up to 2^53, else digit text. */
function out64(x: bigint): number | string {
  return x <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(x) : x.toString();
}

/** A list as a column. */
function column<T>(list: readonly T[]): T[][] {
  return list.map((x) => [x]);
}

/**
 * Squared L2 star discrepancy.
 * @customfunction L2_STAR_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function L2_STAR_DISCREPANCY_SQUARED(points: number[][], dim: number): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.l2StarDiscrepancySquared(d, flat(points)));
}

/**
 * Squared centered discrepancy.
 * @customfunction CENTERED_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function CENTERED_DISCREPANCY_SQUARED(points: number[][], dim: number): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.centeredDiscrepancySquared(d, flat(points)));
}

/**
 * Star discrepancy of a one-dimensional point set.
 * @customfunction STAR_DISCREPANCY_1D
 * @param points Points, coordinates in [0, 1] (unitless).
 * @param work Length of the work area, a whole number (count).
 * @returns The star discrepancy (unitless).
 */
export function STAR_DISCREPANCY_1D(points: number[][], work: number): number {
  const w = checkInteger("work", work, 0, MAX_DIM);
  return call(() => engine().f64.starDiscrepancy1d(w, flat(points)));
}

/**
 * Star discrepancy of a two-dimensional point set.
 * @customfunction STAR_DISCREPANCY_2D
 * @param points Points, one pair per row, coordinates in [0, 1] (unitless).
 * @param work Length of the work area, a whole number (count).
 * @returns The star discrepancy (unitless).
 */
export function STAR_DISCREPANCY_2D(points: number[][], work: number): number {
  const w = checkInteger("work", work, 0, MAX_DIM);
  return call(() => engine().f64.starDiscrepancy2d(w, flat(points)));
}

/**
 * Squared wrap-around discrepancy.
 * @customfunction WRAP_AROUND_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function WRAP_AROUND_DISCREPANCY_SQUARED(points: number[][], dim: number): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.wrapAroundDiscrepancySquared(d, flat(points)));
}

/**
 * Squared mixture discrepancy.
 * @customfunction MIXTURE_DISCREPANCY_SQUARED
 * @param points Point set, one point per row, coordinates in [0, 1] (unitless).
 * @param dim Dimension, a whole number of at least 1 (unitless).
 * @returns The squared discrepancy (unitless).
 */
export function MIXTURE_DISCREPANCY_SQUARED(points: number[][], dim: number): number {
  const d = checkInteger("dim", dim, 0, MAX_DIM);
  return call(() => engine().f64.mixtureDiscrepancySquared(d, flat(points)));
}

/**
 * Mix a 64-bit integer.
 * @customfunction MIX64
 * @param x Input, a whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @returns The mixed value; digit text above 2^53 (unitless).
 */
export function MIX64(x: U64In): number | string {
  return out64(call(() => engine().f64.mix64(u64("x", x))));
}

/**
 * Seed of one dimension.
 * @customfunction DIMENSION_SEED
 * @param seed Seed, a whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param j Dimension index, a whole number (unitless).
 * @returns The seed of the dimension; digit text above 2^53 (unitless).
 */
export function DIMENSION_SEED(seed: U64In, j: number): number | string {
  const index = checkInteger("j", j, 0, MAX_DIM);
  return out64(call(() => engine().f64.dimensionSeed(u64("seed", seed), index)));
}

/**
 * Lattice rule point.
 * @customfunction LATTICE_POINT
 * @param n Point index, a whole number (unitless).
 * @param n_points Number of points, a whole number of at least 1 (count).
 * @param generator Generating vector, whole numbers (unitless).
 * @param out Dimension of the point, a whole number (count).
 * @returns The point, a column of coordinates in [0, 1) (unitless).
 */
export function LATTICE_POINT(
  n: U64In,
  n_points: U64In,
  generator: U64In[][],
  out: number,
): number[][] {
  const len = checkInteger("out", out, 0, MAX_DIM);
  const g = u64s("generator", generator);
  const nn = u64("n", n);
  const np = u64("n_points", n_points);
  return column(call(() => engine().f64.latticePoint(nn, np, len, g)));
}

/**
 * Korobov generating vector.
 * @customfunction KOROBOV_GENERATOR
 * @param a Korobov multiplier, a whole number (unitless).
 * @param n_points Number of points, a whole number of at least 1 (count).
 * @param out Length of the vector, a whole number (count).
 * @returns The generating vector, a column of whole numbers (unitless).
 */
export function KOROBOV_GENERATOR(a: U64In, n_points: U64In, out: number): (number | string)[][] {
  const len = checkInteger("out", out, 0, MAX_DIM);
  const aa = u64("a", a);
  const np = u64("n_points", n_points);
  return column(call(() => engine().f64.korobovGenerator(aa, np, len)).map(out64));
}

/**
 * Shifted lattice rule point.
 * @customfunction SHIFTED_LATTICE_POINT
 * @param n Point index, a whole number (unitless).
 * @param n_points Number of points, a whole number of at least 1 (count).
 * @param generator Generating vector, whole numbers (unitless).
 * @param shift Shift per coordinate, in [0, 1) (unitless).
 * @param out Dimension of the point, a whole number (count).
 * @returns The point, a column of coordinates in [0, 1) (unitless).
 */
export function SHIFTED_LATTICE_POINT(
  n: U64In,
  n_points: U64In,
  generator: U64In[][],
  shift: number[][],
  out: number,
): number[][] {
  const len = checkInteger("out", out, 0, MAX_DIM);
  const g = u64s("generator", generator);
  const s = flat(shift);
  const nn = u64("n", n);
  const np = u64("n_points", n_points);
  return column(call(() => engine().f64.shiftedLatticePoint(nn, np, len, g, s)));
}

/**
 * Component-by-component lattice construction.
 * @customfunction CBC_GENERATOR
 * @param n_points Number of points, a whole number of at least 1 (count).
 * @param weights Weight per coordinate, finite and not negative (unitless).
 * @param out Length of the vector, a whole number (count).
 * @param work Length of the work area, a whole number (count).
 * @returns One row: the generating vector, then the criterion (unitless).
 */
export function CBC_GENERATOR(
  n_points: U64In,
  weights: number[][],
  out: number,
  work: number,
): (number | string)[][] {
  const len = checkInteger("out", out, 0, MAX_DIM);
  const w = checkInteger("work", work, 0, MAX_DIM);
  const np = u64("n_points", n_points);
  const r = call(() => engine().f64.cbcGenerator(np, len, w, flat(weights)));
  return [[...r.generator.map(out64), r.criterion]];
}

/**
 * Lattice criterion of a generating vector.
 * @customfunction LATTICE_CRITERION
 * @param n_points Number of points, a whole number of at least 1 (count).
 * @param generator Generating vector, whole numbers (unitless).
 * @param weights Weight per coordinate, finite and not negative (unitless).
 * @returns The criterion (unitless).
 */
export function LATTICE_CRITERION(
  n_points: U64In,
  generator: U64In[][],
  weights: number[][],
): number {
  const g = u64s("generator", generator);
  const np = u64("n_points", n_points);
  return call(() => engine().f64.latticeCriterion(np, g, flat(weights)));
}

/**
 * Point of an embedded lattice rule.
 * @customfunction EMBEDDED_LATTICE_POINT
 * @param i Point index, a whole number (unitless).
 * @param m_max Largest level, a whole number (unitless).
 * @param generator Generating vector, whole numbers (unitless).
 * @param out Dimension of the point, a whole number (count).
 * @returns The point, a column of coordinates in [0, 1) (unitless).
 */
export function EMBEDDED_LATTICE_POINT(
  i: U64In,
  m_max: number,
  generator: U64In[][],
  out: number,
): number[][] {
  const m = checkInteger("m_max", m_max, 0, MAX_DIM);
  const len = checkInteger("out", out, 0, MAX_DIM);
  const g = u64s("generator", generator);
  const ii = u64("i", i);
  return column(call(() => engine().f64.embeddedLatticePoint(ii, m, len, g)));
}

/**
 * Integer point of an embedded lattice rule.
 * @customfunction EMBEDDED_LATTICE_POINT_U64
 * @param i Point index, a whole number (unitless).
 * @param m_max Largest level, a whole number (unitless).
 * @param generator Generating vector, whole numbers (unitless).
 * @param out Dimension of the point, a whole number (count).
 * @returns The point, a column of whole numbers; digit text above 2^53 (unitless).
 */
export function EMBEDDED_LATTICE_POINT_U64(
  i: U64In,
  m_max: number,
  generator: U64In[][],
  out: number,
): (number | string)[][] {
  const m = checkInteger("m_max", m_max, 0, MAX_DIM);
  const len = checkInteger("out", out, 0, MAX_DIM);
  const g = u64s("generator", generator);
  const ii = u64("i", i);
  return column(call(() => engine().f64.embeddedLatticePointU64(ii, m, len, g)).map(out64));
}

/**
 * Owen scramble of a 64-bit integer.
 * @customfunction OWEN_SCRAMBLE_U64
 * @param x Input, a whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Seed, a whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @returns The scrambled value; digit text above 2^53 (unitless).
 */
export function OWEN_SCRAMBLE_U64(x: U64In, seed: U64In): number | string {
  const xx = u64("x", x);
  const s = u64("seed", seed);
  return out64(call(() => engine().f64.owenScrambleU64(xx, s)));
}

/**
 * Owen-scrambled van der Corput point.
 * @customfunction OWEN_VAN_DER_CORPUT
 * @param n Point index, a whole number (unitless).
 * @param seed Seed, a whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @returns The point in [0, 1) (unitless).
 */
export function OWEN_VAN_DER_CORPUT(n: U64In, seed: U64In): number {
  const nn = u64("n", n);
  const s = u64("seed", seed);
  return call(() => engine().f64.owenVanDerCorput(nn, s));
}

/**
 * Exact radical inverse as a fraction.
 * @customfunction RADICAL_INVERSE_EXACT
 * @param n Index, a whole number (unitless).
 * @param base Base, a whole number of at least 2 (unitless).
 * @returns One row: numerator low, numerator high, denominator low, denominator high (64-bit halves).
 */
export function RADICAL_INVERSE_EXACT(n: U64In, base: number): (number | string)[][] {
  const b = checkInteger("base", base, 0, MAX_DIM);
  const nn = u64("n", n);
  const f = call(() => engine().f64.radicalInverseExact(nn, b));
  return [[f.num_lo, f.num_hi, f.den_lo, f.den_hi].map(out64)];
}

/**
 * Radical inverse.
 * @customfunction RADICAL_INVERSE
 * @param n Index, a whole number (unitless).
 * @param base Base, a whole number of at least 2 (unitless).
 * @returns The radical inverse in [0, 1) (unitless).
 */
export function RADICAL_INVERSE(n: U64In, base: number): number {
  const b = checkInteger("base", base, 0, MAX_DIM);
  const nn = u64("n", n);
  return call(() => engine().f64.radicalInverse(nn, b));
}

/**
 * Van der Corput point.
 * @customfunction VAN_DER_CORPUT
 * @param n Index, a whole number (unitless).
 * @returns The point in [0, 1) (unitless).
 */
export function VAN_DER_CORPUT(n: U64In): number {
  return call(() => engine().f64.vanDerCorput(u64("n", n)));
}

/**
 * Convert a fixed-point numerator to a unit coordinate.
 * @customfunction UNIT_FROM_U64
 * @param x Fixed-point numerator in 2^-64 units, 0 to 2^64 - 1; digit text above 2^53.
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function UNIT_FROM_U64(x: U64In): number {
  return call(() => engine().f64.unitFromU64(u64("x", x)));
}

/**
 * Prime base of a Halton coordinate.
 * @customfunction NTH_PRIME
 * @param j Coordinate index from 0 to 999 (unitless).
 * @returns The prime base from 2 to 7919 (unitless).
 */
export function NTH_PRIME(j: number): number {
  return call(() => engine().f64.nthPrime(checkInteger("j", j, 0, 999)));
}

/**
 * Compute one point.
 * @customfunction HALTON_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function HALTON_POINT(n: U64In, out: number): number[][] {
  return column(
    call(() => engine().f64.haltonPoint(u64("n", n), checkInteger("out", out, 0, 1000))),
  );
}

/**
 * Compute one point.
 * @customfunction SOBOL_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function SOBOL_POINT(n: U64In, out: number): number[][] {
  return column(
    call(() => engine().f64.sobolPoint(u64("n", n), checkInteger("out", out, 0, 1000))),
  );
}

/**
 * Compute one point.
 * @customfunction SOBOL_POINT_U64
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns A column of fixed-point numerators in 2^-64 units; digit text above 2^53.
 */
export function SOBOL_POINT_U64(n: U64In, out: number): (number | string)[][] {
  return column(
    call(() => engine().f64.sobolPointU64(u64("n", n), checkInteger("out", out, 0, 1000))).map(
      out64,
    ),
  );
}

/**
 * Digit-permuted radical inverse.
 * @customfunction SCRAMBLED_RADICAL_INVERSE
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param base One of the first 1000 primes, 2 through 7919 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function SCRAMBLED_RADICAL_INVERSE(n: U64In, base: number, seed: U64In): number {
  return call(() =>
    engine().f64.scrambledRadicalInverse(
      u64("n", n),
      checkInteger("base", base, 0, 7919),
      u64("seed", seed),
    ),
  );
}

/**
 * Digit-permuted radical inverse.
 * @customfunction PERMUTED_RADICAL_INVERSE
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param base One of the first 54 primes, 2 through 251 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function PERMUTED_RADICAL_INVERSE(n: U64In, base: number, seed: U64In): number {
  return call(() =>
    engine().f64.permutedRadicalInverse(
      u64("n", n),
      checkInteger("base", base, 0, 251),
      u64("seed", seed),
    ),
  );
}

/**
 * Compute one transformed point.
 * @customfunction SCRAMBLED_HALTON_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function SCRAMBLED_HALTON_POINT(n: U64In, seed: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.scrambledHaltonPoint(
        u64("n", n),
        u64("seed", seed),
        checkInteger("out", out, 0, 1000),
      ),
    ),
  );
}

/**
 * Compute one transformed point.
 * @customfunction PERMUTED_HALTON_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 54 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function PERMUTED_HALTON_POINT(n: U64In, seed: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.permutedHaltonPoint(
        u64("n", n),
        u64("seed", seed),
        checkInteger("out", out, 0, 54),
      ),
    ),
  );
}

/**
 * Compute one transformed point.
 * @customfunction LEAPED_HALTON_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param leap Integer stride from 1 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function LEAPED_HALTON_POINT(n: U64In, leap: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.leapedHaltonPoint(
        u64("n", n),
        u64("leap", leap),
        checkInteger("out", out, 0, 1000),
      ),
    ),
  );
}

/**
 * Compute one transformed point.
 * @customfunction OWEN_SOBOL_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function OWEN_SOBOL_POINT(n: U64In, seed: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.owenSobolPoint(
        u64("n", n),
        u64("seed", seed),
        checkInteger("out", out, 0, 1000),
      ),
    ),
  );
}

/**
 * Compute one transformed point.
 * @customfunction DIGITAL_SHIFT_SOBOL_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function DIGITAL_SHIFT_SOBOL_POINT(n: U64In, seed: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.digitalShiftSobolPoint(
        u64("n", n),
        u64("seed", seed),
        checkInteger("out", out, 0, 1000),
      ),
    ),
  );
}

/**
 * Compute one transformed point.
 * @customfunction LMS_SOBOL_POINT_U64
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns A column of fixed-point numerators in 2^-64 units; digit text above 2^53.
 */
export function LMS_SOBOL_POINT_U64(n: U64In, seed: U64In, out: number): (number | string)[][] {
  return column(
    call(() =>
      engine().f64.lmsSobolPointU64(
        u64("n", n),
        u64("seed", seed),
        checkInteger("out", out, 0, 1000),
      ),
    ).map(out64),
  );
}

/**
 * Compute one transformed point.
 * @customfunction LMS_SOBOL_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param seed Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function LMS_SOBOL_POINT(n: U64In, seed: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.lmsSobolPoint(u64("n", n), u64("seed", seed), checkInteger("out", out, 0, 1000)),
    ),
  );
}

/**
 * Interlace Sobol coordinates; out times alpha must be at most 1000.
 * @customfunction INTERLACED_SOBOL_POINT_U64
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param alpha Interlacing factor from 1 to 4 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns A column of fixed-point numerators in 2^-64 units; digit text above 2^53.
 */
export function INTERLACED_SOBOL_POINT_U64(
  n: U64In,
  alpha: number,
  out: number,
): (number | string)[][] {
  return column(
    call(() =>
      engine().f64.interlacedSobolPointU64(
        u64("n", n),
        checkInteger("alpha", alpha, 0, 4),
        checkInteger("out", out, 0, 1000),
      ),
    ).map(out64),
  );
}

/**
 * Interlace Sobol coordinates; out times alpha must be at most 1000.
 * @customfunction INTERLACED_SOBOL_POINT
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param alpha Interlacing factor from 1 to 4 (unitless).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function INTERLACED_SOBOL_POINT(n: U64In, alpha: number, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.interlacedSobolPoint(
        u64("n", n),
        checkInteger("alpha", alpha, 0, 4),
        checkInteger("out", out, 0, 1000),
      ),
    ),
  );
}

/**
 * Compute with a fresh Sobol table of the supplied dimension.
 * @customfunction SOBOL_POINT_U64_WITH
 * @param table Table dimension from 1 to 64 (count).
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Output dimension from 1 through table (count).
 * @returns A column of fixed-point numerators in 2^-64 units; digit text above 2^53.
 */
export function SOBOL_POINT_U64_WITH(table: number, n: U64In, out: number): (number | string)[][] {
  return column(
    call(() =>
      engine().f64.sobolPointU64With(
        checkInteger("table", table, 0, 64),
        u64("n", n),
        checkInteger("out", out, 0, 64),
      ),
    ).map(out64),
  );
}

/**
 * Compute with a fresh Sobol table of the supplied dimension.
 * @customfunction SOBOL_POINT_WITH
 * @param table Table dimension from 1 to 64 (count).
 * @param n Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param out Output dimension from 1 through table (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function SOBOL_POINT_WITH(table: number, n: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.sobolPointWith(
        checkInteger("table", table, 0, 64),
        u64("n", n),
        checkInteger("out", out, 0, 64),
      ),
    ),
  );
}

/**
 * Compute with a fresh Sobol table of the supplied dimension.
 * @customfunction SOBOL_POINTS_WITH
 * @param table Table dimension from 1 to 64 (count).
 * @param start Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param count Output length or point count, a whole number from 0 to 16777216 (count).
 * @param out Output length or point count, a whole number from 0 to 16777216 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function SOBOL_POINTS_WITH(
  table: number,
  start: U64In,
  count: number,
  out: number,
): number[][] {
  return column(
    call(() =>
      engine().f64.sobolPointsWith(
        checkInteger("table", table, 0, 64),
        u64("start", start),
        checkInteger("count", count, 0, 16777216),
        checkInteger("out", out, 0, 16777216),
      ),
    ),
  );
}

/**
 * Compute one Hammersley point; i must be below n_points.
 * @customfunction HAMMERSLEY_POINT
 * @param i Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param n_points Set size from 1 to 2^64 - 1; digit text above 2^53 (count).
 * @param out Dimension from 1 to 1000 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function HAMMERSLEY_POINT(i: U64In, n_points: U64In, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.hammersleyPoint(
        u64("i", i),
        u64("n_points", n_points),
        checkInteger("out", out, 0, 1000),
      ),
    ),
  );
}

/**
 * Consecutive Halton points; out is divisible by dim and the last index fits u64.
 * @customfunction HALTON_POINTS
 * @param start Whole number from 0 to 2^64 - 1; digit text above 2^53 (unitless).
 * @param dim Dimension from 1 to 1000 (count).
 * @param out Output length or point count, a whole number from 0 to 16777216 (count).
 * @returns Coordinates in [0, 1), as a column for lists (unitless).
 */
export function HALTON_POINTS(start: U64In, dim: number, out: number): number[][] {
  return column(
    call(() =>
      engine().f64.haltonPoints(
        u64("start", start),
        checkInteger("dim", dim, 0, 1000),
        checkInteger("out", out, 0, 16777216),
      ),
    ),
  );
}
