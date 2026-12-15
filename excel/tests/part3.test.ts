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
const cases: [string, string, (number | string)[], (number | bigint)[]][] = [
  ["UNIT_FROM_U64", "unitFromU64", [0], [0n]],
  ["NTH_PRIME", "nthPrime", [0], [0]],
  ["HALTON_POINT", "haltonPoint", [0, 1], [0n, 1]],
];
for (const name of ["SCRAMBLED", "PERMUTED"]) {
  const prefix = name.toLowerCase();
  cases.push([`${name}_RADICAL_INVERSE`, `${prefix}RadicalInverse`, [0, 2, 0], [0n, 2, 0n]]);
  cases.push([`${name}_HALTON_POINT`, `${prefix}HaltonPoint`, [0, 0, 1], [0n, 0n, 1]]);
}
for (const [id, member] of [
  ["LEAPED_HALTON_POINT", "leapedHaltonPoint"],
  ["OWEN_SOBOL_POINT", "owenSobolPoint"],
  ["DIGITAL_SHIFT_SOBOL_POINT", "digitalShiftSobolPoint"],
  ["LMS_SOBOL_POINT_U64", "lmsSobolPointU64"],
  ["LMS_SOBOL_POINT", "lmsSobolPoint"],
] as const)
  cases.push([id, member, [0, 1, 1], [0n, 1n, 1]]);
for (const suffix of ["", "_U64"]) {
  const member = `sobolPoint${suffix ? "U64" : ""}`;
  cases.push([`SOBOL_POINT${suffix}`, member, [0, 1], [0n, 1]]);
  cases.push([`SOBOL_POINT${suffix}_WITH`, `${member}With`, [2, 0, 1], [2, 0n, 1]]);
  cases.push([
    `INTERLACED_SOBOL_POINT${suffix}`,
    `interlacedSobolPoint${suffix ? "U64" : ""}`,
    [0, 1, 1],
    [0n, 1, 1],
  ]);
}
cases.push(["SOBOL_POINTS_WITH", "sobolPointsWith", [2, 0, 1, 2], [2, 0n, 1, 2]]);

function cells(value: unknown): unknown {
  if (typeof value === "bigint")
    return value <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(value) : value.toString();
  return Array.isArray(value) ? (value as unknown[]).map((x) => [cells(x)]) : value;
}
for (const [id, member, args, native] of cases) {
  await test(`${id} matches ${member} bit for bit for two inputs`, (): void => {
    const fn = Reflect.get(functions, id) as (...a: (number | string)[]) => unknown;
    assert.equal(typeof fn, "function", `missing custom function ${member}`);
    assert.deepEqual(fn(...args), cells(module.f64.call(id.toLowerCase(), native)));
    const position = id.includes("_WITH") ? 1 : 0;
    const next = [...args];
    const wire = [...native];
    next[position] = id === "NTH_PRIME" ? 999 : "18446744073709551615";
    wire[position] = id === "NTH_PRIME" ? 999 : 18446744073709551615n;
    if (id === "LEAPED_HALTON_POINT") {
      next[1] = 1;
      wire[1] = 1n;
    }
    assert.deepEqual(fn(...next), cells(module.f64.call(id.toLowerCase(), wire)));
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
  for (const [id, args] of invalid) {
    const fn = Reflect.get(functions, id) as (...a: (number | string)[]) => unknown;
    assert.throws(() => fn(...args), /#NUM!/);
  }
});
