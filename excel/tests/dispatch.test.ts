import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/qmc.js";
import { engine, setEngine } from "../src/engine.ts";
import {
  SYMMETRIC_DISCREPANCY_SQUARED,
  UNANCHORED_DISCREPANCY_SQUARED,
  WEIGHTED_CENTERED_DISCREPANCY_SQUARED,
  WEIGHTED_L2_STAR_DISCREPANCY_SQUARED,
} from "../src/functions.ts";

const POINTS = [
  [0.25, 0.75],
  [0.5, 0.5],
  [0.875, 0.125],
];
const FLAT = POINTS.flat();
const WEIGHTS = [[1], [0.5]];

test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /not loaded/);
});

test("each function equals the wrapper member bit for bit", async (): Promise<void> => {
  const path = process.env["RICEMATH_QMC_WASM"];
  assert.ok(path !== undefined && path !== "", "RICEMATH_QMC_WASM is not set");
  const module = await load(await readFile(path));
  setEngine(module);
  const f64 = module.f64;
  const same = (a: number, b: number): void => {
    assert.ok(Object.is(a, b), `${String(a)} is not ${String(b)}`);
  };
  same(
    WEIGHTED_L2_STAR_DISCREPANCY_SQUARED(POINTS, 2, WEIGHTS),
    f64.weightedL2StarDiscrepancySquared(2, FLAT, [1, 0.5]),
  );
  same(
    WEIGHTED_CENTERED_DISCREPANCY_SQUARED(POINTS, 2, WEIGHTS),
    f64.weightedCenteredDiscrepancySquared(2, FLAT, [1, 0.5]),
  );
  same(SYMMETRIC_DISCREPANCY_SQUARED(POINTS, 2), f64.symmetricDiscrepancySquared(2, FLAT));
  same(UNANCHORED_DISCREPANCY_SQUARED(POINTS, 2), f64.unanchoredDiscrepancySquared(2, FLAT));
});

test("an invalid input throws #NUM! naming the input", async (): Promise<void> => {
  const path = process.env["RICEMATH_QMC_WASM"];
  assert.ok(path !== undefined && path !== "", "RICEMATH_QMC_WASM is not set");
  setEngine(await load(await readFile(path)));
  assert.throws(() => SYMMETRIC_DISCREPANCY_SQUARED(POINTS, 1.5), /#NUM!.*dim/);
  assert.throws(() => SYMMETRIC_DISCREPANCY_SQUARED([[2]], 1), /#NUM!.*points/);
});
