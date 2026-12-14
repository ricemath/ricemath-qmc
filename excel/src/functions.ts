import { call, checkInteger, engine } from "./engine.ts";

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
  return call(() =>
    engine().f64.weightedL2StarDiscrepancySquared(d, flat(points), flat(weights)),
  );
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
