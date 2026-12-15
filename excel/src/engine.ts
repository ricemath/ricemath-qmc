import { QmcError, STATUS } from "../../wasm/js/qmc.js";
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

/** An Excel `#NUM!` error that names the input. */
export function numError(input: string): Error {
  return makeError("#NUM!", `invalid input: ${input}`);
}

/** Check that a number is a whole number in `[min, max]`; throw `#NUM!` naming the input. */
export function checkInteger(input: string, value: number, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max) {
    throw numError(input);
  }
  return value;
}

/** Run a wrapper call and map `QmcError` to an Excel error; other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof QmcError) {
      const kind = error.status & 0xff;
      if (kind === STATUS.INVALID_INPUT || kind === STATUS.LENGTH_MISMATCH) {
        throw makeError("#NUM!", `invalid input: ${error.input}`);
      }
      throw makeError("#VALUE!", `${error.code}: ${error.reason}`);
    }
    throw error;
  }
}
