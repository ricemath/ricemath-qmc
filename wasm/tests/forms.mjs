// Number forms of the JavaScript package: node --test wasm/tests/forms.mjs [module.wasm]
// One call for each form of docs/number-forms.tsv, compared with the plain function; edge cases; coverage.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { F32_FORMS, RATIO_FORMS } from "../js/qmc.forms.js";
import { load, QmcError, STATUS } from "../js/qmc.js";

const wasm = process.argv.find((a) => a.endsWith(".wasm")) ?? "target/wasm/ricemath_qmc_wasm.wasm";
const m = await load(readFileSync(wasm));
const pts = [0.25, 0.75, 0.5, 0.5];

// Example arguments for the plain function of each member (all values are exact in f32).
const EXAMPLE = {
  haltonPoints: [1n, 2, 2], hammersleyPoint: [1n, 8n, 2], haltonPoint: [3n, 2],
  weightedL2StarDiscrepancySquared: [2, pts, [1, 1]], weightedCenteredDiscrepancySquared: [2, pts, [1, 1]],
  symmetricDiscrepancySquared: [2, pts], unanchoredDiscrepancySquared: [2, pts],
  l2StarDiscrepancySquared: [2, pts], centeredDiscrepancySquared: [2, pts],
  starDiscrepancy1d: [4, [0.25, 0.75]], starDiscrepancy2d: [4, pts],
  wrapAroundDiscrepancySquared: [2, pts], mixtureDiscrepancySquared: [2, pts],
  latticePoint: [3n, 8n, 2, [1n, 3n]], shiftedLatticePoint: [3n, 8n, 2, [1n, 3n], [0.25, 0.5]],
  cbcGenerator: [4n, 2, 64, [1, 0.25]], latticeCriterion: [4n, [1n, 3n], [1, 0.25]],
  embeddedLatticePoint: [3n, 3, 2, [1n, 3n]], owenVanDerCorput: [5n, 7n], owenSobolPoint: [5n, 7n, 2],
  digitalShiftSobolPoint: [5n, 7n, 2], lmsSobolPoint: [5n, 7n, 2], scrambledRadicalInverse: [5n, 3, 7n],
  scrambledHaltonPoint: [5n, 7n, 2], leapedHaltonPoint: [5n, 3n, 2], permutedRadicalInverse: [5n, 3, 7n],
  permutedHaltonPoint: [5n, 7n, 2], radicalInverse: [5n, 3], vanDerCorput: [5n], unitFromU64: [1n << 62n],
  sobolPoint: [5n, 2], interlacedSobolPoint: [5n, 2, 2], sobolPointWith: [3, 5n, 3], sobolPointsWith: [3, 1n, 2, 6],
};
// Positions of the real arguments of a ratio form.
const REAL = {
  weightedL2StarDiscrepancySquared: [1, 2], weightedCenteredDiscrepancySquared: [1, 2],
  symmetricDiscrepancySquared: [1], unanchoredDiscrepancySquared: [1], l2StarDiscrepancySquared: [1],
  centeredDiscrepancySquared: [1], wrapAroundDiscrepancySquared: [1], mixtureDiscrepancySquared: [1],
  latticeCriterion: [2],
};
const ratio = (x) => ({ num: BigInt(x * 1024), den: 1024n });
const exactArgs = (member) => EXAMPLE[member].map((a, k) => (REAL[member].includes(k) ? a.map(ratio) : a));

/** Read the forms of the list: the functions of this package with a form other than `-`. */
function listed() {
  const [head, ...rows] = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8").trim().split("\n");
  const names = head.split("\t");
  const snake = (s) => s.replace(/[A-Z]|(?<=\D)\d/g, (c) => `_${c.toLowerCase()}`);
  const have = new Set(Object.keys(m.f32).filter((k) => k !== "call").map(snake));
  return rows.map((r) => Object.fromEntries(r.split("\t").map((v, k) => [names[k], v])))
    .filter((r) => have.has(r.function));
}

test("coverage: each form of the list is there, or the page says why not", () => {
  const f32 = new Set(F32_FORMS.map(([, member]) => member)), ratios = new Set(RATIO_FORMS.map(([, member]) => member));
  const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
  const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");
  for (const r of listed()) {
    const member = camel(r.function);
    assert.equal(f32.has(member), r.f32 !== "-", `f32 form of ${member}`);
    if (f32.has(member)) assert.equal(typeof m.f64[`${member}F32`], "function", `${member}F32`);
    if (r.ratio !== "-") assert(ratios.has(member) && typeof m.f64[`${member}Ratio`] === "function", `${member}Ratio`);
    else assert(!ratios.has(member), `${member}Ratio must not exist`);
    if (r.ratio === "-" && r.f32 !== "-") assert(page.includes(`\`${member}\``) || page.includes("no exact form"), `page names ${member}`);
  }
  for (const [form, member] of [...F32_FORMS, ...RATIO_FORMS]) {
    assert(EXAMPLE[member], `test has no example for ${member}`);
    assert.equal(typeof m.f64[form], "function", form);
  }
});

test("each f32 form equals the single-precision function", () => {
  for (const [form, member] of F32_FORMS) {
    const args = EXAMPLE[member];
    const expected = m.f32[member](...args);
    assert.deepEqual(m.f64[form](...args), expected, form);
  }
});

test("each ratio form equals the plain function with the exact numbers", () => {
  for (const [form, member] of RATIO_FORMS) {
    assert.equal(m.f64[form](...exactArgs(member)), m.f64[member](...EXAMPLE[member]), form);
  }
});

test("f32 input is rounded; a value above the range of f32 is an error", () => {
  const a = m.f64.l2StarDiscrepancySquaredF32(1, [0.1]);
  assert.equal(a, m.f32.l2StarDiscrepancySquared(1, [Math.fround(0.1)]));
  assert.equal(a, Math.fround(a));
  assert.throws(() => m.f64.l2StarDiscrepancySquaredF32(1, [1e39]), (e) => e instanceof QmcError && e.status === STATUS.INVALID_INPUT);
});

test("2^53 + 1 is an error as a bigint; as a ratio it is rounded", () => {
  const big = 2n ** 53n + 1n;
  assert.throws(() => m.f64.l2StarDiscrepancySquaredRatio(1, [big]), QmcError);
  assert.throws(() => m.f64.l2StarDiscrepancySquaredRatio(1, [2n ** 63n]), QmcError);
  assert.throws(() => m.f64.l2StarDiscrepancySquaredRatio(1, [0.5]), QmcError);
  assert.equal(m.f64.l2StarDiscrepancySquaredRatio(1, [1n]), m.f64.l2StarDiscrepancySquared(1, [1]));
  assert.doesNotThrow(() => m.f64.l2StarDiscrepancySquaredRatio(1, [{ num: big, den: 1n << 60n }]));
});

test("a denominator of 0 is an error; a mixed call and the sign of a ratio work", () => {
  assert.throws(() => m.f64.l2StarDiscrepancySquaredRatio(1, [{ num: 1n, den: 0n }]), (e) => e instanceof QmcError && e.status === STATUS.INVALID_INPUT);
  const mixed = m.f64.weightedL2StarDiscrepancySquaredRatio(1, [{ num: -2n, den: -4n }], [1n]);
  assert.equal(mixed, m.f64.weightedL2StarDiscrepancySquared(1, [0.5], [1]));
  const third = m.f64.l2StarDiscrepancySquaredRatio(1, [{ num: 1n, den: 3n }]);
  assert.equal(third, m.f64.l2StarDiscrepancySquared(1, [1 / 3]));
});
