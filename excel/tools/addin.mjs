// Build tool of the Excel add-in. Standard library only.
//   node excel/tools/addin.mjs functions-json [--check] [--excel <dir>]
//   node excel/tools/addin.mjs check-manifest [--excel <dir>]
//   node excel/tools/addin.mjs build <out>
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HOST_URL = "https://localhost:3000/";
// Files that `build` writes, relative to the output folder; every manifest URL must be one.
const BUILD_FILES = ["functions.html", "functions.json", "excel/src/register.js"];

function fail(message) {
  console.error(`FAILED: ${message}`);
  process.exit(1);
}

/** Cut a text at the commas that are not inside brackets. */
function splitTop(text) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const c = text[i];
    if ("([<".includes(c)) depth += 1;
    else if (")]>".includes(c)) depth -= 1;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p) => p.trim()).filter((p) => p !== "");
}

/** Map a TypeScript type to the metadata type and dimensionality. */
function metaType(name, type) {
  const t = type.replace(/\s+/g, " ").trim();
  const matrix = t.endsWith("[][]");
  const base = matrix ? t.slice(0, -4) : t;
  const table = {
    number: "number",
    string: "string",
    boolean: "boolean",
    U64In: "any",
    IntegerColumn: "any",
    "number | string": "any",
    "(number | string)": "any",
  };
  const kind = table[base];
  if (kind === undefined) fail(`${name}: no metadata type for "${t}"`);
  const wide = base === "IntegerColumn";
  return { type: kind, dimensionality: matrix || wide ? "matrix" : "scalar" };
}

/** The custom functions of one source text, in source order. */
function parseSource(text) {
  const found = [];
  const re = /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const m of text.matchAll(re)) {
    if (!m[1].includes("@customfunction")) continue;
    const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trimEnd());
    const description = [];
    const tags = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) tags[tags.length - 1] += ` ${line.trim()}`;
      else if (line.trim() !== "") description.push(line.trim());
    }
    const id = tags.find((t) => t.startsWith("@customfunction"))?.split(/\s+/)[1] ?? m[2];
    if (description.length === 0) fail(`${id}: the JSDoc block has no description`);
    const docs = new Map();
    let result = "";
    for (const tag of tags) {
      const p = /^@param\s+(\w+)\s*(.*)$/.exec(tag);
      if (p) docs.set(p[1], p[2].trim());
      const r = /^@returns\s*(.*)$/.exec(tag);
      if (r) result = r[1].trim();
    }
    const parameters = splitTop(m[3]).map((decl) => {
      const d = /^(\w+)\??\s*:\s*([\s\S]+)$/.exec(decl);
      if (!d) fail(`${id}: cannot read the parameter "${decl}"`);
      const text = docs.get(d[1]);
      if (text === undefined || text === "") fail(`${id}: @param ${d[1]} has no text`);
      return { name: d[1], description: text, ...metaType(`${id}.${d[1]}`, d[2]) };
    });
    for (const name of docs.keys()) {
      if (!parameters.some((p) => p.name === name)) fail(`${id}: @param ${name} is not a parameter`);
    }
    if (result === "") fail(`${id}: the JSDoc block has no @returns text`);
    found.push({
      id,
      name: id,
      description: description.join(" "),
      parameters,
      result: { description: result, ...metaType(`${id} result`, m[4]) },
    });
  }
  return found;
}

function functionsJson(excel) {
  const dir = join(excel, "src");
  const files = ["functions.ts"].filter((f) => existsSync(join(dir, f)));
  const list = files.flatMap((f) => parseSource(readFileSync(join(dir, f), "utf8")));
  const ids = new Set();
  for (const f of list) {
    if (ids.has(f.id)) fail(`${f.id}: the id is used twice`);
    ids.add(f.id);
  }
  return `${JSON.stringify({ functions: list }, null, 2)}\n`;
}

function runFunctionsJson(excel, check) {
  const expected = functionsJson(excel);
  const file = join(excel, "generated", "functions.json");
  if (!check) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, expected);
    console.log(`wrote ${file}`);
    return;
  }
  if (!existsSync(file)) fail(`${file} does not exist; run functions-json`);
  const have = readFileSync(file, "utf8").split("\n");
  const want = expected.split("\n");
  for (let i = 0; i < Math.max(have.length, want.length); i += 1) {
    if (have[i] === want[i]) continue;
    let fn = "(none)";
    for (let j = Math.min(i, want.length - 1); j >= 0; j -= 1) {
      const id = /^ {6}"id": "(\w+)"/.exec(want[j]);
      if (id) {
        fn = id[1];
        break;
      }
    }
    fail(
      `functions.json is stale at line ${i + 1}, function ${fn}\n` +
        `  expected: ${want[i] ?? "(end)"}\n  found:    ${have[i] ?? "(end)"}`,
    );
  }
  console.log(`functions.json matches the JSDoc (${(want.join("\n").match(/"id":/g) ?? []).length} functions)`);
}

/** Check that the tags nest and close. */
function checkWellFormed(xml) {
  const text = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  const stack = [];
  let last = 0;
  const re = /<(\/?)([\w:.-]+)((?:[^>"']|"[^"]*"|'[^']*')*?)(\/?)>/g;
  for (const m of text.matchAll(re)) {
    if (text.slice(last, m.index).includes("<")) fail("manifest.xml: a stray '<'");
    last = m.index + m[0].length;
    if (m[4] === "/") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest.xml: the tag </${m[2]}> does not match`);
  }
  if (text.slice(last).includes("<")) fail("manifest.xml: a stray '<'");
  if (stack.length > 0) fail(`manifest.xml: the tag <${stack.pop()}> is not closed`);
}

function checkManifest(excel) {
  const file = join(excel, "manifest.xml");
  if (!existsSync(file)) fail(`${file} does not exist`);
  const xml = readFileSync(file, "utf8");
  checkWellFormed(xml);
  const guid = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(guid)) {
    fail(`manifest.xml: <Id> "${guid}" is not a GUID`);
  }
  const pkg = JSON.parse(readFileSync(join(excel, "package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  if (version !== `${pkg.version}.0`) {
    fail(`manifest.xml: Version "${version}" is not "${pkg.version}.0" (package.json plus .0)`);
  }
  const strings = new Map(
    [...xml.matchAll(/<bt:(?:String|Url) id="([^"]+)" DefaultValue="([^"]*)"/g)].map((m) => [
      m[1],
      m[2],
    ]),
  );
  for (const m of xml.matchAll(/resid="([^"]+)"/g)) {
    if (!strings.has(m[1])) fail(`manifest.xml: resid "${m[1]}" has no resource`);
  }
  const ns = /<Namespace resid="([^"]+)"/.exec(xml)?.[1];
  if (ns === undefined || strings.get(ns) !== "QMC") fail("manifest.xml: the namespace is not QMC");
  if (!/<Runtime [^>]*lifetime="long"/.test(xml)) fail('manifest.xml: no Runtime lifetime="long"');
  for (const set of ["CustomFunctionsRuntime", "SharedRuntime"]) {
    if (!xml.includes(`<Set Name="${set}" MinVersion="1.1"`)) fail(`manifest.xml: no ${set} 1.1`);
  }
  const urls = [...xml.matchAll(/<bt:Url id="[^"]+" DefaultValue="([^"]*)"/g)].map((m) => m[1]);
  urls.push(/<SourceLocation DefaultValue="([^"]*)"/.exec(xml)?.[1] ?? "");
  for (const url of urls) {
    const path = url.startsWith(HOST_URL) ? url.slice(HOST_URL.length) : undefined;
    if (path === undefined || !BUILD_FILES.includes(path)) {
      fail(`manifest.xml: "${url}" is not a file that the build writes`);
    }
  }
  console.log(`manifest.xml is valid (${urls.length} URLs, namespace QMC)`);
}

function run(command, args) {
  const r = spawnSync(command, args, { stdio: "inherit" });
  if (r.status !== 0) fail(`${command} ${args.join(" ")} exited with ${r.status}`);
}

function build(excel, out) {
  const repo = resolve(excel, "..");
  mkdirSync(out, { recursive: true });
  run("tsc", ["-p", join(excel, "tsconfig.json"), "--noEmit", "false", "--outDir", out, "--rootDir", repo]);
  mkdirSync(join(out, "wasm", "js"), { recursive: true });
  copyFileSync(join(repo, "wasm", "js", "qmc.js"), join(out, "wasm", "js", "qmc.js"));
  const wasm = join(repo, "target", "wasm", "ricemath_qmc_wasm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, join(out, "ricemath_qmc_wasm.wasm"));
  else console.log(`SKIPPED: ${wasm} is not built; the module is not copied`);
  copyFileSync(join(excel, "src", "functions.html"), join(out, "functions.html"));
  copyFileSync(join(excel, "generated", "functions.json"), join(out, "functions.json"));
  copyFileSync(join(excel, "manifest.xml"), join(out, "manifest.xml"));
  for (const file of [...BUILD_FILES, "manifest.xml"]) {
    if (!existsSync(join(out, file))) fail(`the build did not write ${file}`);
  }
  console.log(`built ${out}`);
}

const args = process.argv.slice(2);
const flag = (name) => {
  const i = args.indexOf(name);
  return i < 0 ? undefined : args.splice(i, i + 2 > args.length ? 1 : 2).at(-1);
};
const excelArg = flag("--excel");
const excel = excelArg ? resolve(excelArg) : resolve(dirname(fileURLToPath(import.meta.url)), "..");
const check = args.includes("--check");
const command = args[0];
if (command === "functions-json") runFunctionsJson(excel, check);
else if (command === "check-manifest") checkManifest(excel);
else if (command === "build" && args[1]) build(excel, resolve(args[1]));
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
