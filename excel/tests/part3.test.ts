import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/qmc.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_QMC_WASM;
assert.ok(path, "RICEMATH_QMC_WASM is not set");
const module = await load(await readFile(path));
setEngine(module);
const cases: [string, (number | string)[], (number | bigint)[]][] = [
  ["UNIT_FROM_U64", [0], [0n]],
  ["NTH_PRIME", [0], [0]],
  ["HALTON_POINT", [0, 1], [0n, 1]],
];
for (const name of ["SCRAMBLED", "PERMUTED"]) {
  cases.push([`${name}_RADICAL_INVERSE`, [0, 2, 0], [0n, 2, 0n]]);
  cases.push([`${name}_HALTON_POINT`, [0, 0, 1], [0n, 0n, 1]]);
}
for (const id of [
  "LEAPED_HALTON_POINT",
  "OWEN_SOBOL_POINT",
  "DIGITAL_SHIFT_SOBOL_POINT",
  "LMS_SOBOL_POINT_U64",
  "LMS_SOBOL_POINT",
] as const)
  cases.push([id, [0, 1, 1], [0n, 1n, 1]]);
for (const suffix of ["", "_U64"]) {
  cases.push([`SOBOL_POINT${suffix}`, [0, 1], [0n, 1]]);
  cases.push([`SOBOL_POINT${suffix}_WITH`, [2, 0, 1], [2, 0n, 1]]);
  cases.push([`INTERLACED_SOBOL_POINT${suffix}`, [0, 1, 1], [0n, 1, 1]]);
}
cases.push(["SOBOL_POINTS_WITH", [2, 0, 1, 2], [2, 0n, 1, 2]]);

function cells(value: unknown): unknown {
  if (typeof value === "bigint")
    return value <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(value) : value.toString();
  return Array.isArray(value) ? (value as unknown[]).map((x) => [cells(x)]) : value;
}
for (const [id, args, native] of cases) {
  await test(`${id} matches the wrapper bit for bit for two inputs`, (): void => {
    const fn = Reflect.get(functions, id) as (...a: (number | string)[]) => unknown;
    assert.equal(typeof fn, "function", `missing custom function ${id}`);
    const member = Object.keys(module.f64).find(
      (key) => key.toLowerCase() === id.replaceAll("_", "").toLowerCase(),
    );
    const wrapper = Reflect.get(module.f64, member ?? "") as (...a: (number | bigint)[]) => unknown;
    assert.deepEqual(fn(...args), cells(wrapper(...native)));
    const position = id.includes("_WITH") ? 1 : 0;
    const next = [...args];
    const wire = [...native];
    next[position] = id === "NTH_PRIME" ? 999 : "18446744073709551615";
    wire[position] = id === "NTH_PRIME" ? 999 : 18446744073709551615n;
    if (id === "LEAPED_HALTON_POINT") {
      next[1] = 1;
      wire[1] = 1n;
    }
    assert.deepEqual(fn(...next), cells(wrapper(...wire)));
  });
}
await test("one invalid input per module maps to #NUM!", (): void => {
  const invalid: [string, (number | string)[]][] = [
    ["UNIT_FROM_U64", [Infinity]],
    ["NTH_PRIME", [1000]],
    ["SCRAMBLED_RADICAL_INVERSE", [0, 4, 0]],
    ["OWEN_SOBOL_POINT", [0, 0, 0]],
    ["SOBOL_POINT", [0, 0]],
  ];
  for (const value of [NaN, Infinity, -1, 0.5, 2 ** 53, "18446744073709551616"]) {
    assert.throws(() => functions.UNIT_FROM_U64(value), /#NUM!.*x/);
  }
  for (const [id, args] of invalid) {
    const fn = Reflect.get(functions, id) as (...a: (number | string)[]) => unknown;
    assert.throws(() => fn(...args), /#NUM!/);
  }
});
