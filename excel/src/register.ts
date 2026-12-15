import { load } from "../../wasm/js/qmc.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as functions from "./functions.ts";

// Only the parts of the Office.js runtime that this page uses. Office.js itself is loaded
// by the page; no typings package is needed.
type ErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
interface ExcelFunctionError extends Error {
  code: ErrorCode;
}
declare const Office: { onReady(callback: () => void): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: ErrorCode, message?: string) => ExcelFunctionError;
  ErrorCode: { invalidNumber: ErrorCode; notAvailable: ErrorCode; invalidValue: ErrorCode };
};

/** The wasm module that the build writes next to the page. */
const MODULE_FILE = "ricemath_qmc_wasm.wasm";

/** Every custom function by id: the ids of functions.json, and no other. */
export const FUNCTION_MAP: Record<string, (...args: never[]) => unknown> = {
  WEIGHTED_L2_STAR_DISCREPANCY_SQUARED: functions.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED,
  WEIGHTED_CENTERED_DISCREPANCY_SQUARED: functions.WEIGHTED_CENTERED_DISCREPANCY_SQUARED,
  SYMMETRIC_DISCREPANCY_SQUARED: functions.SYMMETRIC_DISCREPANCY_SQUARED,
  UNANCHORED_DISCREPANCY_SQUARED: functions.UNANCHORED_DISCREPANCY_SQUARED,
  L2_STAR_DISCREPANCY_SQUARED: functions.L2_STAR_DISCREPANCY_SQUARED,
  CENTERED_DISCREPANCY_SQUARED: functions.CENTERED_DISCREPANCY_SQUARED,
  STAR_DISCREPANCY_1D: functions.STAR_DISCREPANCY_1D,
  STAR_DISCREPANCY_2D: functions.STAR_DISCREPANCY_2D,
  WRAP_AROUND_DISCREPANCY_SQUARED: functions.WRAP_AROUND_DISCREPANCY_SQUARED,
  MIXTURE_DISCREPANCY_SQUARED: functions.MIXTURE_DISCREPANCY_SQUARED,
  MIX64: functions.MIX64,
  DIMENSION_SEED: functions.DIMENSION_SEED,
  LATTICE_POINT: functions.LATTICE_POINT,
  KOROBOV_GENERATOR: functions.KOROBOV_GENERATOR,
  SHIFTED_LATTICE_POINT: functions.SHIFTED_LATTICE_POINT,
  CBC_GENERATOR: functions.CBC_GENERATOR,
  LATTICE_CRITERION: functions.LATTICE_CRITERION,
  EMBEDDED_LATTICE_POINT: functions.EMBEDDED_LATTICE_POINT,
  EMBEDDED_LATTICE_POINT_U64: functions.EMBEDDED_LATTICE_POINT_U64,
  OWEN_SCRAMBLE_U64: functions.OWEN_SCRAMBLE_U64,
  OWEN_VAN_DER_CORPUT: functions.OWEN_VAN_DER_CORPUT,
  RADICAL_INVERSE_EXACT: functions.RADICAL_INVERSE_EXACT,
  RADICAL_INVERSE: functions.RADICAL_INVERSE,
  VAN_DER_CORPUT: functions.VAN_DER_CORPUT,
  UNIT_FROM_U64: functions.UNIT_FROM_U64,
  NTH_PRIME: functions.NTH_PRIME,
  HALTON_POINT: functions.HALTON_POINT,
  SOBOL_POINT: functions.SOBOL_POINT,
  SOBOL_POINT_U64: functions.SOBOL_POINT_U64,
  SCRAMBLED_RADICAL_INVERSE: functions.SCRAMBLED_RADICAL_INVERSE,
  PERMUTED_RADICAL_INVERSE: functions.PERMUTED_RADICAL_INVERSE,
  SCRAMBLED_HALTON_POINT: functions.SCRAMBLED_HALTON_POINT,
  PERMUTED_HALTON_POINT: functions.PERMUTED_HALTON_POINT,
  LEAPED_HALTON_POINT: functions.LEAPED_HALTON_POINT,
  OWEN_SOBOL_POINT: functions.OWEN_SOBOL_POINT,
  DIGITAL_SHIFT_SOBOL_POINT: functions.DIGITAL_SHIFT_SOBOL_POINT,
  LMS_SOBOL_POINT_U64: functions.LMS_SOBOL_POINT_U64,
  LMS_SOBOL_POINT: functions.LMS_SOBOL_POINT,
  INTERLACED_SOBOL_POINT_U64: functions.INTERLACED_SOBOL_POINT_U64,
  INTERLACED_SOBOL_POINT: functions.INTERLACED_SOBOL_POINT,
  SOBOL_POINT_U64_WITH: functions.SOBOL_POINT_U64_WITH,
  SOBOL_POINT_WITH: functions.SOBOL_POINT_WITH,
  SOBOL_POINTS_WITH: functions.SOBOL_POINTS_WITH,
  HAMMERSLEY_POINT: functions.HAMMERSLEY_POINT,
  HALTON_POINTS: functions.HALTON_POINTS,
};

/** Load the module, set the engine and the error factory, then associate every id. */
async function start(): Promise<void> {
  const response = await fetch(new URL(MODULE_FILE, location.href));
  setEngine(await load(await response.arrayBuffer()));
  const codes: Record<ExcelErrorCode, ErrorCode> = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(FUNCTION_MAP)) {
    CustomFunctions.associate(id, fn);
  }
}

if (typeof Office !== "undefined") {
  void Office.onReady(() => {
    start().catch((error: unknown) => {
      console.error("QMC: the add-in did not start", error);
    });
  });
}
