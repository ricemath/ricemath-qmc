import { QmcError } from "../../wasm/js/qmc.js";
import type { Module } from "../../wasm/js/qmc.js";

/** Excel error codes that the functions return. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Module | undefined;
let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`, { cause: code });

/** Set the loaded wasm module. */
export function setEngine(module: Module): void {
  current = module;
}

/** The loaded wasm module. Throws before `setEngine`. */
export function engine(): Module {
  if (current === undefined) {
    throw new Error("the QMC engine is not loaded");
  }
  return current;
}

/** Set the factory of Excel errors (the add-in passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** Run a wrapper call and map `QmcError` to an Excel error; other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof QmcError) {
      if (error.code === "INVALID_INPUT" || error.code === "LENGTH_MISMATCH") {
        throw makeError("#NUM!", `invalid input: ${error.input}`);
      }
      throw makeError("#VALUE!", `${error.code}: ${error.reason}`);
    }
    throw error;
  }
}
