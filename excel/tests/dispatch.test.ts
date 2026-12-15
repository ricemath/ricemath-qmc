import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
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

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /not loaded/);
});

await test("each function equals the wrapper member bit for bit", async (): Promise<void> => {
  const path = process.env.RICEMATH_QMC_WASM;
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

await test("an invalid input throws #NUM! naming the input", async (): Promise<void> => {
  const path = process.env.RICEMATH_QMC_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_QMC_WASM is not set");
  setEngine(await load(await readFile(path)));
  assert.throws(() => SYMMETRIC_DISCREPANCY_SQUARED(POINTS, 1.5), /#NUM!.*dim/);
  assert.throws(() => SYMMETRIC_DISCREPANCY_SQUARED([[2]], 1), /#NUM!.*points/);
});

await test("the gate type-checks source and tests without mixing project and file arguments", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const block = gate.split('step "Excel: tsc --strict --noEmit"')[1]?.split("\nstep ")[0];
  assert.ok(block);
  const result = spawnSync("bash", ["-ec", `excel_need() { command -v "$1"; }\n${block}`], {
    cwd: new URL("../../", import.meta.url),
    env: {
      ...process.env,
      JS_TOOLS: process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools"),
    },
    encoding: "utf8",
    timeout: 20000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

await test("typed lint applies to Excel source and tests from the repository root", (): void => {
  const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
  const result = spawnSync(
    `${tools}/node_modules/.bin/eslint`,
    ["--config", "excel/eslint.config.mjs", "--max-warnings", "0", "excel/src", "excel/tests"],
    { cwd: new URL("../../", import.meta.url), encoding: "utf8", timeout: 20000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
