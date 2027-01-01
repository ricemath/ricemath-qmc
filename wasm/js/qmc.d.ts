// Hand-written declarations of wasm/js/qmc.js.

import type { FormFunctions } from "./qmc.forms.js";

/** u64 input: a BigInt, or an integer number. */
export type U64 = bigint | number;

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  LENGTH_MISMATCH: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;

export class QmcError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  /** Full status code of the call. */
  status: number;
  /** Name of the status kind. */
  code: string;
  /** Name of the failed input (detail field). */
  input: string;
  /** Reason text of the detail record. */
  reason: string;
}

/** Exact input of a ratio form: a bigint, or a ratio with bigint parts. A bigint is a 64-bit integer that a double holds. */
export type Exact = bigint | { readonly num: bigint; readonly den: bigint };

/** Exact fraction: numerator and denominator as 64-bit halves. */
export interface Fraction {
  readonly num_lo: bigint;
  readonly num_hi: bigint;
  readonly den_lo: bigint;
  readonly den_hi: bigint;
}

/** Result of a CBC construction. */
export interface CbcResult {
  readonly generator: readonly bigint[];
  readonly criterion: number;
}

export interface Functions {
  call(name: string, args: readonly unknown[]): unknown;
  radicalInverse(n: U64, base: number): number;
  vanDerCorput(n: U64): number;
  unitFromU64(x: U64): number;
  owenVanDerCorput(n: U64, seed: U64): number;
  nthPrime(j: number): number;
  mix64(x: U64): bigint;
  dimensionSeed(seed: U64, j: number): bigint;
  owenScrambleU64(x: U64, seed: U64): bigint;
  haltonPoint(n: U64, outLen: number): readonly number[];
  scrambledRadicalInverse(n: U64, base: number, seed: U64): number;
  scrambledHaltonPoint(n: U64, seed: U64, outLen: number): readonly number[];
  leapedHaltonPoint(n: U64, leap: U64, outLen: number): readonly number[];
  owenSobolPoint(n: U64, seed: U64, outLen: number): readonly number[];
  hammersleyPoint(i: U64, nPoints: U64, outLen: number): readonly number[];
  haltonPoints(start: U64, dim: number, outLen: number): readonly number[];
  korobovGenerator(a: U64, nPoints: U64, outLen: number): readonly bigint[];
  latticePoint(n: U64, nPoints: U64, outLen: number, generator: readonly U64[]): readonly number[];
  shiftedLatticePoint(n: U64, nPoints: U64, outLen: number, generator: readonly U64[], shift: readonly number[]): readonly number[];
  sobolPoint(n: U64, outLen: number): readonly number[];
  sobolPointU64(n: U64, outLen: number): readonly bigint[];
  sobolPointU64With(dim: number, n: U64, outLen: number): readonly bigint[];
  sobolPointWith(dim: number, n: U64, outLen: number): readonly number[];
  sobolPointsWith(dim: number, start: U64, count: number, outLen: number): readonly number[];
  l2StarDiscrepancySquared(dim: number, points: readonly number[]): number;
  centeredDiscrepancySquared(dim: number, points: readonly number[]): number;
  wrapAroundDiscrepancySquared(dim: number, points: readonly number[]): number;
  mixtureDiscrepancySquared(dim: number, points: readonly number[]): number;
  symmetricDiscrepancySquared(dim: number, points: readonly number[]): number;
  unanchoredDiscrepancySquared(dim: number, points: readonly number[]): number;
  weightedL2StarDiscrepancySquared(dim: number, points: readonly number[], weights: readonly number[]): number;
  weightedCenteredDiscrepancySquared(dim: number, points: readonly number[], weights: readonly number[]): number;
  starDiscrepancy1d(workLen: number, points: readonly number[]): number;
  starDiscrepancy2d(workLen: number, points: readonly number[]): number;
  cbcGenerator(nPoints: U64, outLen: number, workLen: number, weights: readonly number[]): CbcResult;
  latticeCriterion(nPoints: U64, generator: readonly U64[], weights: readonly number[]): number;
  embeddedLatticePoint(i: U64, mMax: number, outLen: number, generator: readonly U64[]): readonly number[];
  radicalInverseExact(n: U64, base: number): Fraction;
  embeddedLatticePointU64(i: U64, mMax: number, outLen: number, generator: readonly U64[]): readonly bigint[];
  permutedRadicalInverse(n: U64, base: number, seed: U64): number;
  permutedHaltonPoint(n: U64, seed: U64, outLen: number): readonly number[];
  digitalShiftSobolPoint(n: U64, seed: U64, outLen: number): readonly number[];
  lmsSobolPointU64(n: U64, seed: U64, outLen: number): readonly bigint[];
  lmsSobolPoint(n: U64, seed: U64, outLen: number): readonly number[];
  interlacedSobolPointU64(n: U64, alpha: number, outLen: number): readonly bigint[];
  interlacedSobolPoint(n: U64, alpha: number, outLen: number): readonly number[];
}

/** Precision object: `call` by function name, plus one member per function. */
export type Precision = Functions;

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision & FormFunctions;
  readonly f32: Precision;
}

/** With no argument, load the qmc.wasm file packaged next to qmc.js (Node: node:fs; browser: fetch). */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
