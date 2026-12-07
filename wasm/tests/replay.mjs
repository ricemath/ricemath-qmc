import assert from "node:assert/strict";
import { readFileSync, createReadStream } from "node:fs";
import { createInterface } from "node:readline";
import { load } from "../js/qmc.js";
const module = await WebAssembly.compile(readFileSync(process.argv[3] ?? "target/wasm/ricemath_qmc_wasm.wasm"));
assert.deepEqual(WebAssembly.Module.imports(module), [], "module must have no imports");
const m = await load(module), e = m.exports;
const seen = new Set(), cache = new Map();
let source;
let count = 0, end, differences = 0;
const fail = (message) => { console.error(message); if (++differences === 20) process.exit(1); };
const slots = (s) => s === "-" ? [] : s.split(",").map((x) => {
  assert.match(x, /^[0-9a-f]{16}$/); return BigInt(`0x${x}`);
});
// Keep u64 and NaN payloads in integer views across the wire.
function call(type, id, encoded, key) {
  if (cache.has(key)) return cache.get(key);
  const args = slots(encoded);
  const address = e.rm_qmc_wasm_args(args.length);
  let view = new DataView(e.memory.buffer);
  args.forEach((bits, k) => view.setBigUint64(address + 8 * k, bits, true));
  const status = (type === "f64" ? e.rm_qmc_wasm_call : e.rm_qmc_wasm_call_f32)(id);
  view = new DataView(e.memory.buffer);
  const base = e.rm_qmc_wasm_result_ptr();
  const result = Array.from({ length: e.rm_qmc_wasm_result_len() }, (_, k) => view.getBigUint64(base + 8 * k, true).toString(16).padStart(16, "0")).join(",") || "-";
  const fieldBytes = new Uint8Array(e.memory.buffer, e.rm_qmc_wasm_error_ptr() + 48, 32);
  const field = new TextDecoder().decode(fieldBytes.subarray(0, fieldBytes.indexOf(0) < 0 ? 32 : fieldBytes.indexOf(0))) || "-";
  const got = { status, result, field };
  if (status === 0) cache.set(key, got);
  return got;
}
async function replay(path, fresh = false) {
const samples = new Map();
let bad = 0;
for await (const line of createInterface({ input: createReadStream(path), crlfDelay: Infinity })) {
  assert.equal(end, undefined, "data after END");
  if (line.startsWith("END ")) { assert.match(line, /^END \d+$/); end = Number(line.slice(4)); continue; }
  const fields = line.split("\t");
  assert.equal(fields.length, 8);
  const [marker, type, number, label, args, results, status, field] = fields;
  assert.equal(marker, "R"); assert(["f32", "f64"].includes(type));
  const id = Number(number);
  assert(Number.isInteger(id) && id >= 0 && id < m.functionNames.length);
  seen.add(id); count++;
  if (fresh) {
    if (Number(status)) bad++;
    else {
      const key = `${type}:${id}`;
      if (!samples.has(key)) samples.set(key, new Set());
      samples.get(key).add(label);
    }
  }
  const file = label.split(":")[0];
  if (source !== file) { cache.clear(); source = file; }
  const got = call(type, id, args, `${type}:${id}:${args}`);
  try { assert.deepEqual(got, { status: Number(status), result: results, field }); }
  catch { fail(`${label} ${type} ${m.functionNames[id]}: ${JSON.stringify(got, (_, x) => typeof x === "bigint" ? x.toString(16) : x)}`); }
}
assert.equal(count, end, "row count differs from END");
assert(count > 0);
assert.deepEqual([...seen].sort((a, b) => a - b), m.functionNames.map((_, i) => i), "function without a replay line");
if (fresh) {
  assert.equal(bad, 20, "ten invalid calls per precision");
  assert.equal(samples.size, 90);
  for (const labels of samples.values()) assert.equal(labels.size, 100);
}
assert.equal(differences, 0, `${differences} replay differences`);
console.log(`wasm replay: ${count} ${fresh ? "fresh" : "fixture"} rows with equal bits`);
}
await replay(process.argv[2] ?? "target/wasm/fixture_results.tsv");
if (process.argv[4]) {
  count = 0; end = undefined; cache.clear(); seen.clear();
  await replay(process.argv[4], true);
}
for (const p of [m.f64, m.f32]) {
  for (const [member, name, args] of [
    ["radicalInverse", "radical_inverse", [17n, 3]],
    ["hammersleyPoint", "hammersley_point", [3n, 16n, 4]],
    ["haltonPoints", "halton_points", [7n, 2, 6]],
  ]) assert.deepEqual(p[member](...args), p.call(name, args));
}
assert.equal(differences, 0, `${differences} replay differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
