import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/qmc.js";
import { engine, setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import {
  bitsToNumber,
  numberToBits,
  readFixture,
  readResults,
  slotBits,
  splitLabel,
  type ResultLine,
} from "./lib/fixtures.ts";

type Cell = number | string;
type Kind = "f" | "u" | "x" | "c";
interface Binding {
  kind: Kind;
  run: (a: Slots) => unknown;
}

/** Argument slots of one line, read as the wire says. */
class Slots {
  private readonly slots: readonly string[];
  constructor(slots: readonly string[]) {
    this.slots = slots;
  }
  get length(): number {
    return this.slots.length;
  }
  /** A 64-bit integer, as number or digit text. */
  u(i: number): Cell {
    const b = slotBits(this.slots[i] ?? "");
    return b <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(b) : b.toString();
  }
  /** A double. */
  d(i: number): number {
    return bitsToNumber(slotBits(this.slots[i] ?? ""));
  }
  doubles(from: number, to = this.length): number[][] {
    return [Array.from({ length: Math.max(0, to - from) }, (_, k) => this.d(from + k))];
  }
  us(from: number, to = this.length): Cell[][] {
    return [Array.from({ length: Math.max(0, to - from) }, (_, k) => this.u(from + k))];
  }
}

const bindings = new Map<number, Binding>([
  [0, { kind: "f", run: (a: Slots): unknown => f.RADICAL_INVERSE(a.u(0), a.d(1)) }],
  [1, { kind: "f", run: (a: Slots): unknown => f.VAN_DER_CORPUT(a.u(0)) }],
  [3, { kind: "f", run: (a: Slots): unknown => f.OWEN_VAN_DER_CORPUT(a.u(0), a.u(1)) }],
  [5, { kind: "u", run: (a: Slots): unknown => f.MIX64(a.u(0)) }],
  [6, { kind: "u", run: (a: Slots): unknown => f.DIMENSION_SEED(a.u(0), a.d(1)) }],
  [7, { kind: "u", run: (a: Slots): unknown => f.OWEN_SCRAMBLE_U64(a.u(0), a.u(1)) }],
  [15, { kind: "u", run: (a: Slots): unknown => f.KOROBOV_GENERATOR(a.u(0), a.u(1), a.d(2)) }],
  [16, { kind: "f", run: (a: Slots): unknown => f.LATTICE_POINT(a.u(0), a.u(1), a.us(3), a.d(2)) }],
  [
    17,
    {
      kind: "f",
      run: (a: Slots): unknown => {
        const end = 4 + a.d(3);
        return f.SHIFTED_LATTICE_POINT(a.u(0), a.u(1), a.us(4, end), a.doubles(end), a.d(2));
      },
    },
  ],
  [
    23,
    { kind: "f", run: (a: Slots): unknown => f.L2_STAR_DISCREPANCY_SQUARED(a.doubles(1), a.d(0)) },
  ],
  [
    24,
    { kind: "f", run: (a: Slots): unknown => f.CENTERED_DISCREPANCY_SQUARED(a.doubles(1), a.d(0)) },
  ],
  [
    25,
    {
      kind: "f",
      run: (a: Slots): unknown => f.WRAP_AROUND_DISCREPANCY_SQUARED(a.doubles(1), a.d(0)),
    },
  ],
  [
    26,
    { kind: "f", run: (a: Slots): unknown => f.MIXTURE_DISCREPANCY_SQUARED(a.doubles(1), a.d(0)) },
  ],
  [
    27,
    {
      kind: "f",
      run: (a: Slots): unknown => f.SYMMETRIC_DISCREPANCY_SQUARED(a.doubles(1), a.d(0)),
    },
  ],
  [
    28,
    {
      kind: "f",
      run: (a: Slots): unknown => f.UNANCHORED_DISCREPANCY_SQUARED(a.doubles(1), a.d(0)),
    },
  ],
  [
    29,
    { kind: "f", run: (a: Slots): unknown => weighted(a, f.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED) },
  ],
  [
    30,
    { kind: "f", run: (a: Slots): unknown => weighted(a, f.WEIGHTED_CENTERED_DISCREPANCY_SQUARED) },
  ],
  [31, { kind: "f", run: (a: Slots): unknown => f.STAR_DISCREPANCY_1D(a.doubles(1), a.d(0)) }],
  [32, { kind: "f", run: (a: Slots): unknown => f.STAR_DISCREPANCY_2D(a.doubles(1), a.d(0)) }],
  [
    33,
    {
      kind: "c",
      run: (a: Slots): unknown => f.CBC_GENERATOR(a.u(0), a.doubles(3), a.d(1), a.d(2)),
    },
  ],
  [
    34,
    {
      kind: "f",
      run: (a: Slots): unknown => {
        const end = 2 + a.d(1);
        return f.LATTICE_CRITERION(a.u(0), a.us(2, end), a.doubles(end));
      },
    },
  ],
  [
    35,
    {
      kind: "f",
      run: (a: Slots): unknown => f.EMBEDDED_LATTICE_POINT(a.u(0), a.d(1), a.us(3), a.d(2)),
    },
  ],
  [36, { kind: "x", run: (a: Slots): unknown => f.RADICAL_INVERSE_EXACT(a.u(0), a.d(1)) }],
  [
    37,
    {
      kind: "u",
      run: (a: Slots): unknown => f.EMBEDDED_LATTICE_POINT_U64(a.u(0), a.d(1), a.us(3), a.d(2)),
    },
  ],
  [2, { kind: "f", run: (a): unknown => f.UNIT_FROM_U64(a.u(0)) }],
  [4, { kind: "f", run: (a): unknown => f.NTH_PRIME(a.d(0)) }],
  [8, { kind: "f", run: (a): unknown => f.HALTON_POINT(a.u(0), a.d(1)) }],
  [9, { kind: "f", run: (a): unknown => f.SCRAMBLED_RADICAL_INVERSE(a.u(0), a.d(1), a.u(2)) }],
  [10, { kind: "f", run: (a): unknown => f.SCRAMBLED_HALTON_POINT(a.u(0), a.u(1), a.d(2)) }],
  [11, { kind: "f", run: (a): unknown => f.LEAPED_HALTON_POINT(a.u(0), a.u(1), a.d(2)) }],
  [12, { kind: "f", run: (a): unknown => f.OWEN_SOBOL_POINT(a.u(0), a.u(1), a.d(2)) }],
  [13, { kind: "f", run: (a): unknown => f.HAMMERSLEY_POINT(a.u(0), a.u(1), a.d(2)) }],
  [14, { kind: "f", run: (a): unknown => f.HALTON_POINTS(a.u(0), a.d(1), a.d(2)) }],
  [18, { kind: "f", run: (a): unknown => f.SOBOL_POINT(a.u(0), a.d(1)) }],
  [19, { kind: "u", run: (a): unknown => f.SOBOL_POINT_U64(a.u(0), a.d(1)) }],
  [20, { kind: "u", run: (a): unknown => f.SOBOL_POINT_U64_WITH(a.d(0), a.u(1), a.d(2)) }],
  [21, { kind: "f", run: (a): unknown => f.SOBOL_POINT_WITH(a.d(0), a.u(1), a.d(2)) }],
  [22, { kind: "f", run: (a): unknown => f.SOBOL_POINTS_WITH(a.d(0), a.u(1), a.d(2), a.d(3)) }],
  [38, { kind: "f", run: (a): unknown => f.PERMUTED_RADICAL_INVERSE(a.u(0), a.d(1), a.u(2)) }],
  [39, { kind: "f", run: (a): unknown => f.PERMUTED_HALTON_POINT(a.u(0), a.u(1), a.d(2)) }],
  [40, { kind: "f", run: (a): unknown => f.DIGITAL_SHIFT_SOBOL_POINT(a.u(0), a.u(1), a.d(2)) }],
  [41, { kind: "u", run: (a): unknown => f.LMS_SOBOL_POINT_U64(a.u(0), a.u(1), a.d(2)) }],
  [42, { kind: "f", run: (a): unknown => f.LMS_SOBOL_POINT(a.u(0), a.u(1), a.d(2)) }],
  [43, { kind: "u", run: (a): unknown => f.INTERLACED_SOBOL_POINT_U64(a.u(0), a.d(1), a.d(2)) }],
  [44, { kind: "f", run: (a): unknown => f.INTERLACED_SOBOL_POINT(a.u(0), a.d(1), a.d(2)) }],
]);

function weighted(a: Slots, fn: (p: number[][], dim: number, w: number[][]) => number): number {
  const end = 2 + a.d(1);
  return fn(a.doubles(2, end), a.d(0), a.doubles(end));
}

/** The Excel error that a status code maps to. */
function mappedError(status: number): string {
  const kind = status & 0xff;
  return kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
}

/** Cells of a result, row by row. */
function cells(value: unknown): Cell[] {
  return Array.isArray(value) ? (value as unknown[]).flatMap(cells) : [value as Cell];
}

/** Compare the result cells of one line with the expected slots, bit for bit. */
function compare(line: ResultLine, kind: Kind, got: Cell[]): void {
  assert.equal(got.length, line.result.length, `${line.label}: result length`);
  got.forEach((cell, i) => {
    const want = slotBits(line.result[i] ?? "");
    const isFloat = kind === "f" || (kind === "c" && i === got.length - 1);
    const bits = isFloat ? numberToBits(Number(cell)) : BigInt(cell);
    assert.equal(bits, want, `${line.label} cell ${String(i)}`);
  });
}

function replayLine(line: ResultLine, binding: Binding): void {
  const args = new Slots(line.args);
  if (line.status !== 0) {
    assert.throws(
      () => binding.run(args),
      (e: Error) => e.message.startsWith(mappedError(line.status)),
      `${line.label}: status ${String(line.status)}`,
    );
    return;
  }
  compare(line, binding.kind, cells(binding.run(args)));
}

const results = process.env.RICEMATH_QMC_RESULTS;
const wasm = process.env.RICEMATH_QMC_WASM;
assert.ok(results !== undefined && results !== "", "RICEMATH_QMC_RESULTS is not set");
assert.ok(wasm !== undefined && wasm !== "", "RICEMATH_QMC_WASM is not set");
setEngine(await load(await readFile(wasm)));
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const ids = [...source.matchAll(/@customfunction (\w+)/g)].map((m) => m[1]);
function coverage(available: ReadonlyMap<number, Binding>, customIds = ids): void {
  for (const member of Object.keys(engine().f64).filter((key) => key !== "call")) {
    const id = engine().functionNames.findIndex(
      (name) => name.replaceAll("_", "") === member.toLowerCase(),
    );
    const name = engine().functionNames[id]?.toUpperCase();
    assert.ok(available.has(id), `missing replay binding: ${member}`);
    assert.equal(
      customIds.filter((entry) => entry === name).length,
      1,
      `missing or duplicate custom function: ${member}`,
    );
    assert.equal(typeof Reflect.get(f, name ?? ""), "function", `missing export: ${member}`);
  }
}
await test("every wrapper member has exactly one custom function and replay binding", (): void => {
  coverage(bindings);
});
await test("a missing binding or custom function fails and names each wrapper member", (): void => {
  for (const member of Object.keys(engine().f64).filter((key) => key !== "call")) {
    const id = engine().functionNames.findIndex(
      (name) => name.replaceAll("_", "") === member.toLowerCase(),
    );
    const name = engine().functionNames[id]?.toUpperCase();
    const missing = new Map(bindings);
    missing.delete(id);
    const named =
      (prefix: string) =>
      (error: Error): boolean =>
        error.message === `${prefix}: ${member}`;
    assert.throws(() => {
      coverage(missing);
    }, named("missing replay binding"));
    assert.throws(() => {
      coverage(
        bindings,
        ids.filter((entry) => entry !== name),
      );
    }, named("missing or duplicate custom function"));
    assert.throws(() => {
      coverage(bindings, [...ids, name]);
    }, named("missing or duplicate custom function"));
  }
});
const lines = await readResults(results);
const groups = new Map<number, ResultLine[]>();

for (const line of lines) {
  assert.ok(
    bindings.has(line.id),
    `missing replay binding: ${engine().functionNames[line.id] ?? String(line.id)}`,
  );
  const group = groups.get(line.id) ?? [];
  group.push(line);
  groups.set(line.id, group);
}
let replayed = 0;
for (const [id, binding] of bindings) {
  await test(`native replay of ${engine().functionNames[id] ?? String(id)} gives the same bits`, (): void => {
    const rows = groups.get(id) ?? [];
    assert.ok(rows.length > 0, `no line was replayed for function ${String(id)}`);
    for (const line of rows) {
      replayLine(line, binding);
      replayed += 1;
    }
  });
}
assert.equal(replayed, lines.length, "every R line is replayed");
console.log(`excel replay: ${String(replayed)} lines with equal bits`);

await test("each labelled fixture row exists and the row counts are known", async (): Promise<void> => {
  const counts = new Map<string, number>();
  for (const [name, rows] of [
    ["cases.tsv", 12],
    ["discrepancy.tsv", 48],
    ["discrepancy_f32.tsv", 48],
    ["integers.tsv", 3926],
  ] as const) {
    const table = await readFixture(
      new URL(`../../tests/fixtures/${name}`, import.meta.url).pathname,
    );
    counts.set(`fixtures/${name}`, table.length);
    assert.equal(table.length, rows, name);
  }
  for (const line of lines) {
    const { file, row } = splitLabel(line.label);
    const known = counts.get(file);
    if (known !== undefined) {
      assert.ok(row >= 1 && row <= known, `${line.label} is outside its file`);
    }
  }
});

await test("invalid unsigned integer text returns #NUM! naming the input", (): void => {
  for (const value of ["", "-1", "1.5", "18446744073709551616", "0x10"]) {
    assert.throws(() => f.LATTICE_POINT(value, 1, [[1]], 1), /#NUM!.*n/);
  }
});
