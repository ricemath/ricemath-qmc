// JavaScript wrapper of the ricemath-qmc WebAssembly module. Computes nothing: every number comes from the module.

/** Status codes: the C error kinds and the wrapper code for a malformed call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  LENGTH_MISMATCH: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
});

/** Error thrown for a failed call. */
export class QmcError extends Error {
  /**
   * @param {number} status Full status code of the call.
   * @param {string} code Name of the status kind.
   * @param {string} input Name of the failed input (detail field).
   * @param {string} reason Reason text of the detail record.
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}${reason ? `: ${reason}` : ""}`);
    this.name = "QmcError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * @typedef {{name: string, kind: string}} Argument
 * @typedef {{member: string, name: string, args: Argument[], result: string}} Entry
 * @typedef {[string, unknown]} Slot
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_qmc_wasm_error_ptr: () => number,
 *   rm_qmc_wasm_status_name: (status: number) => number,
 *   rm_qmc_wasm_args: (length: number) => number,
 *   rm_qmc_wasm_result_ptr: () => number,
 *   rm_qmc_wasm_result_len: () => number,
 *   rm_qmc_wasm_function_count: () => number,
 *   rm_qmc_wasm_function_name: (index: number) => number,
 *   rm_qmc_wasm_version: () => number,
 *   rm_qmc_wasm_call: (index: number) => number,
 *   rm_qmc_wasm_call_f32: (index: number) => number
 * }} QmcExports
 */

// Argument kinds: u = u64 (BigInt or integer), i = integer, f = float, F = float list,
// U = u64 list, "#name" = length of the list `name`. Result kinds: f float, i integer, u u64,
// P float list, U u64 list, X exact fraction, C generator and criterion.
// Row: member, function name, argument names with kinds, result kind.
const TABLE = [
  ["radicalInverse", "radical_inverse", "n:u,base:i", "f"],
  ["vanDerCorput", "van_der_corput", "n:u", "f"],
  ["unitFromU64", "unit_from_u64", "x:u", "f"],
  ["owenVanDerCorput", "owen_van_der_corput", "n:u,seed:u", "f"],
  ["nthPrime", "nth_prime", "j:i", "i"],
  ["mix64", "mix64", "x:u", "u"],
  ["dimensionSeed", "dimension_seed", "seed:u,j:i", "u"],
  ["owenScrambleU64", "owen_scramble_u64", "x:u,seed:u", "u"],
  ["haltonPoint", "halton_point", "n:u,outLen:i", "P"],
  ["scrambledRadicalInverse", "scrambled_radical_inverse", "n:u,base:i,seed:u", "f"],
  ["scrambledHaltonPoint", "scrambled_halton_point", "n:u,seed:u,outLen:i", "P"],
  ["leapedHaltonPoint", "leaped_halton_point", "n:u,leap:u,outLen:i", "P"],
  ["owenSobolPoint", "owen_sobol_point", "n:u,seed:u,outLen:i", "P"],
  ["hammersleyPoint", "hammersley_point", "i:u,nPoints:u,outLen:i", "P"],
  ["haltonPoints", "halton_points", "start:u,dim:i,outLen:i", "P"],
  ["korobovGenerator", "korobov_generator", "a:u,nPoints:u,outLen:i", "U"],
  ["latticePoint", "lattice_point", "n:u,nPoints:u,outLen:i,generator:U", "P"],
  ["shiftedLatticePoint", "shifted_lattice_point", "n:u,nPoints:u,outLen:i,#generator,generator:U,shift:F", "P"],
  ["sobolPoint", "sobol_point", "n:u,outLen:i", "P"],
  ["sobolPointU64", "sobol_point_u64", "n:u,outLen:i", "U"],
  ["sobolPointU64With", "sobol_point_u64_with", "dim:i,n:u,outLen:i", "U"],
  ["sobolPointWith", "sobol_point_with", "dim:i,n:u,outLen:i", "P"],
  ["sobolPointsWith", "sobol_points_with", "dim:i,start:u,count:i,outLen:i", "P"],
  ["l2StarDiscrepancySquared", "l2_star_discrepancy_squared", "dim:i,points:F", "f"],
  ["centeredDiscrepancySquared", "centered_discrepancy_squared", "dim:i,points:F", "f"],
  ["wrapAroundDiscrepancySquared", "wrap_around_discrepancy_squared", "dim:i,points:F", "f"],
  ["mixtureDiscrepancySquared", "mixture_discrepancy_squared", "dim:i,points:F", "f"],
  ["symmetricDiscrepancySquared", "symmetric_discrepancy_squared", "dim:i,points:F", "f"],
  ["unanchoredDiscrepancySquared", "unanchored_discrepancy_squared", "dim:i,points:F", "f"],
  ["weightedL2StarDiscrepancySquared", "weighted_l2_star_discrepancy_squared", "dim:i,#points,points:F,weights:F", "f"],
  ["weightedCenteredDiscrepancySquared", "weighted_centered_discrepancy_squared", "dim:i,#points,points:F,weights:F", "f"],
  ["starDiscrepancy1d", "star_discrepancy_1d", "workLen:i,points:F", "f"],
  ["starDiscrepancy2d", "star_discrepancy_2d", "workLen:i,points:F", "f"],
  ["cbcGenerator", "cbc_generator", "nPoints:u,outLen:i,workLen:i,weights:F", "C"],
  ["latticeCriterion", "lattice_criterion", "nPoints:u,#generator,generator:U,weights:F", "f"],
  ["embeddedLatticePoint", "embedded_lattice_point", "i:u,mMax:i,outLen:i,generator:U", "P"],
  ["radicalInverseExact", "radical_inverse_exact", "n:u,base:i", "X"],
  ["embeddedLatticePointU64", "embedded_lattice_point_u64", "i:u,mMax:i,outLen:i,generator:U", "U"],
  ["permutedRadicalInverse", "permuted_radical_inverse", "n:u,base:i,seed:u", "f"],
  ["permutedHaltonPoint", "permuted_halton_point", "n:u,seed:u,outLen:i", "P"],
  ["digitalShiftSobolPoint", "digital_shift_sobol_point", "n:u,seed:u,outLen:i", "P"],
  ["lmsSobolPointU64", "lms_sobol_point_u64", "n:u,seed:u,outLen:i", "U"],
  ["lmsSobolPoint", "lms_sobol_point", "n:u,seed:u,outLen:i", "P"],
  ["interlacedSobolPointU64", "interlaced_sobol_point_u64", "n:u,alpha:i,outLen:i", "U"],
  ["interlacedSobolPoint", "interlaced_sobol_point", "n:u,alpha:i,outLen:i", "P"],
].map(([member, name, args, result]) => ({
  member,
  name,
  result,
  args: args.split(",").map((a) => {
    if (a.startsWith("#")) return { name: a.slice(1), kind: "#" };
    const [argName, kind] = a.split(":");
    return { name: argName, kind };
  }),
}));

/**
 * @param {DataView} view
 * @param {number} offset
 * @param {number} size
 */
const text = (view, offset, size) => {
  const bytes = new Uint8Array(view.buffer, view.byteOffset + offset, size);
  const end = bytes.indexOf(0);
  return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
};

/** @param {string} reason */
const bad = (reason) => new QmcError(STATUS.BAD_CALL, "bad_call", "", reason);

/**
 * Make the precision object over one call export.
 * @param {QmcExports} exports
 * @param {readonly string[]} functionNames
 * @param {(index: number) => number} callExport
 */
function precision(exports, functionNames, callExport) {
  // A view is made after each export call: the memory can grow.
  const view = () => new DataView(exports.memory.buffer);
  /** @param {number} address */
  const cstring = (address) => text(view(), address, exports.memory.buffer.byteLength - address);
  /** @param {number} status */
  const fail = (status) => {
    const v = view();
    const base = exports.rm_qmc_wasm_error_ptr();
    const name = cstring(exports.rm_qmc_wasm_status_name(status));
    throw new QmcError(status, name, text(v, base + 48, 32), text(v, base + 80, 128));
  };
  /**
   * @param {Entry} entry
   * @param {readonly unknown[]} values
   */
  const slots = (entry, values) => {
    const given = entry.args.filter((a) => a.kind !== "#");
    if (!Array.isArray(values) || values.length !== given.length) throw bad("wrong argument count");
    const named = new Map(given.map((a, k) => [a.name, values[k]]));
    /** @type {Slot[]} */
    const out = [];
    for (const a of entry.args) {
      if (a.kind === "#") out.push(["i", /** @type {readonly unknown[]} */ (named.get(a.name)).length]);
      else if (a.kind === "F" || a.kind === "U") {
        for (const x of /** @type {readonly unknown[]} */ (named.get(a.name))) out.push([a.kind === "F" ? "f" : "u", x]);
      } else out.push([a.kind, named.get(a.name)]);
    }
    return out;
  };
  /**
   * @param {string} kind
   * @param {DataView} v
   * @param {number} base
   * @param {number} n
   */
  const decode = (kind, v, base, n) => {
    /** @param {number} k */
    const f = (k) => v.getFloat64(base + 8 * k, true);
    /** @param {number} k */
    const u = (k) => v.getBigUint64(base + 8 * k, true);
    /**
     * @template T
     * @param {(index: number) => T} g
     * @param {number} size
     */
    const all = (g, size) => Object.freeze(Array.from({ length: size }, (_, k) => g(k)));
    switch (kind) {
      case "f":
      case "i":
        return f(0);
      case "u":
        return u(0);
      case "P":
        return all(f, n);
      case "U":
        return all(u, n);
      case "X":
        return Object.freeze({ num_lo: u(0), num_hi: u(1), den_lo: u(2), den_hi: u(3) });
      default:
        return Object.freeze({ generator: all(u, n - 1), criterion: f(n - 1) });
    }
  };
  /**
   * @param {Entry} entry
   * @param {readonly unknown[]} values
   */
  const run = (entry, values) => {
    const list = slots(entry, values);
    const address = exports.rm_qmc_wasm_args(list.length);
    if (address === 0 && list.length > 0) throw bad("list too long");
    const w = view();
    list.forEach(([kind, x], k) => {
      if (kind === "u") w.setBigUint64(address + 8 * k, BigInt.asUintN(64, BigInt(/** @type {number | bigint | string | boolean} */ (x))), true);
      else w.setFloat64(address + 8 * k, Number(x), true);
    });
    const status = callExport(functionNames.indexOf(entry.name));
    if (status !== 0) fail(status);
    return decode(entry.result, view(), exports.rm_qmc_wasm_result_ptr(), exports.rm_qmc_wasm_result_len());
  };
  const byName = new Map(TABLE.map((e) => [e.name, e]));
  /** @type {Record<string,
   *   ((...args: unknown[]) => unknown) | ((name: string, args: readonly unknown[]) => unknown)
   * >} */
  const object = {
    /**
     * @param {string} name
     * @param {readonly unknown[]} args
     */
    call(name, args) {
      const entry = byName.get(name);
      if (entry === undefined || !functionNames.includes(name)) throw bad(`unknown function name: ${name}`);
      return run(entry, args);
    },
  };
  for (const entry of TABLE) object[entry.member] = /** @param {...unknown} args */ (...args) => run(entry, args);
  return Object.freeze(object);
}

/** File name of the module that the npm package holds next to this file. */
const PACKAGED = "qmc.wasm";

/**
 * Read the packaged module: node:fs in Node (a file: URL), fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === "file:") {
    // Variable specifiers: a browser bundle and the type check do not resolve the node: modules.
    const fsName = "node:fs/promises", urlName = "node:url";
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module. With no argument, load the qmc.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: object, f32: object}>}
 */
export async function load(source) {
  const bytes = source === undefined ? await packaged() : source;
  const made = /** @type {WebAssembly.WebAssemblyInstantiatedSource | WebAssembly.Instance} */ (
    await WebAssembly.instantiate(bytes, {})
  );
  const instance = /** @type {WebAssembly.WebAssemblyInstantiatedSource} */ (made).instance
    ?? /** @type {WebAssembly.Instance} */ (made);
  const exports = /** @type {QmcExports} */ (instance.exports);
  /** @param {number} address */
  const read = (address) =>
    text(new DataView(exports.memory.buffer), address, exports.memory.buffer.byteLength - address);
  const names = [];
  for (let k = 0; k < exports.rm_qmc_wasm_function_count(); k++) {
    names.push(read(exports.rm_qmc_wasm_function_name(k)));
  }
  const functionNames = Object.freeze(names);
  return Object.freeze({
    version: read(exports.rm_qmc_wasm_version()),
    exports,
    functionNames,
    f64: precision(exports, functionNames, (n) => exports.rm_qmc_wasm_call(n)),
    f32: precision(exports, functionNames, (n) => exports.rm_qmc_wasm_call_f32(n)),
  });
}
