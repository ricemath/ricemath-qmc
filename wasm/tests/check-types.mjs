import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as api from "../js/qmc.js";
const read = (name) => readFileSync(new URL(`../js/${name}`, import.meta.url), "utf8");
const equalNames = (a, b) => assert.deepEqual([...a].sort(), [...b].sort());
const js = read("qmc.js"), ts = read("qmc.d.ts");
assert(!/export\s*(?:\{|default\b)/.test(js), "unsupported export syntax");
const names = (source, pattern) => [...source.matchAll(pattern)].map((m) => m[1]);
equalNames(names(js, /export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/g), Object.keys(api));
equalNames(names(ts, /export\s+(?:const|class|function)\s+(\w+)/g), Object.keys(api));
const m = await api.load(readFileSync(process.argv[2] ?? "target/wasm/ricemath_qmc_wasm.wasm"));
const body = ts.match(/export interface Functions\s*\{([^}]+)\}/)?.[1];
assert(body, "missing Functions interface");
const forms = read("qmc.forms.d.ts").match(/export interface FormFunctions\s*\{([^}]+)\}/)?.[1];
assert(forms, "missing FormFunctions interface");
const plain = names(body, /^\s*(\w+)\(/gm);
equalNames([...plain, ...names(forms, /^\s*(\w+)\(/gm)], Object.keys(m.f64));
equalNames(Object.keys(m.f32), plain);
const pkg = JSON.parse(read("package.json"));
assert.equal(pkg.private, undefined, "the npm package is public");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${Object.keys(api).length} exports; ${Object.keys(m.f64).length} Functions members`);
