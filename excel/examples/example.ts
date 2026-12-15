import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/qmc.js";
import { setEngine } from "../src/engine.ts";
import {
  CENTERED_DISCREPANCY_SQUARED,
  LATTICE_POINT,
  MIX64,
  RADICAL_INVERSE,
  SOBOL_POINTS_WITH,
  VAN_DER_CORPUT,
} from "../src/functions.ts";

/** A cell value with 12 significant digits, as an Excel user sees it. */
function show(value: unknown): string {
  if (typeof value === "number") {
    return String(Number(value.toPrecision(12)));
  }
  if (typeof value === "string") {
    return value;
  }
  throw new Error("unexpected cell value");
}

/** A result as one line: a spill row or column is shown cell by cell. */
function cells(result: unknown): string {
  if (Array.isArray(result)) {
    return result.map((row: unknown) => cells(row)).join(" ");
  }
  return show(result);
}

/** Print one formula and its value, or the error cell and its hover message. */
function row(formula: string, run: () => unknown): void {
  try {
    console.log(`${formula} | ${cells(run())}`);
  } catch (error) {
    if (!(error instanceof Error) || typeof error.cause !== "string") {
      throw error;
    }
    console.log(`${formula} | ${error.cause} ${error.message.slice(error.cause.length + 1)}`);
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm module>");
}
setEngine(await load(readFileSync(path)));

row("=QMC.VAN_DER_CORPUT(5)", () => VAN_DER_CORPUT(5));
row("=QMC.RADICAL_INVERSE(5, 3)", () => RADICAL_INVERSE(5, 3));
row("=QMC.MIX64(0)", () => MIX64(0));
row("=QMC.CENTERED_DISCREPANCY_SQUARED(A1:A2, 1)", () =>
  CENTERED_DISCREPANCY_SQUARED([[0.25], [0.75]], 1),
);
row("=QMC.LATTICE_POINT(3, 89, B1:B2, 2)", () => LATTICE_POINT(3, 89, [[1], [55]], 2));
row("=QMC.RADICAL_INVERSE(5, 1)", () => RADICAL_INVERSE(5, 1));
row("=QMC.LATTICE_POINT(0, 7, <16777217 cells>, 1)", () =>
  LATTICE_POINT(0, 7, [new Array<number>(16777217).fill(1)], 1),
);
