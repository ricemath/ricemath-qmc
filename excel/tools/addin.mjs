// Build tool of the Excel add-in (standard library only).
//   node excel/tools/addin.mjs functions-json [--check] [--excel <dir>]
//   node excel/tools/addin.mjs check-manifest [--excel <dir>]
//   node excel/tools/addin.mjs build <out>
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HOST = "https://localhost:3000/";
// The files that `build` writes, relative to the output folder; each manifest URL is one.
const BUILT = ["functions.html", "functions.json", "excel/src/register.js"];
const TYPES = { number: "number", string: "string", boolean: "boolean", U64In: "any" };

function fail(message) {
  console.error(`FAILED: ${message}`);
  process.exit(1);
}

/** Cut a text at the commas that are not inside brackets. */
function splitTop(text) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (const [i, c] of [...text].entries()) {
    if ("([<".includes(c)) depth += 1;
    else if (")]>".includes(c)) depth -= 1;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  return [...parts, text.slice(start)].map((p) => p.trim()).filter((p) => p !== "");
}

/** Map a TypeScript type to the metadata type and dimensionality. */
function metaType(where, type) {
  const t = type.replace(/\s+/g, " ").trim();
  const matrix = t.endsWith("[][]") || t === "IntegerColumn";
  const base = t.endsWith("[][]") ? t.slice(0, -4) : t;
  const kind = base === "IntegerColumn" || base.includes("number | string") ? "any" : TYPES[base];
  if (kind === undefined) fail(`${where}: no metadata type for "${t}"`);
  return { type: kind, dimensionality: matrix ? "matrix" : "scalar" };
}

/** The custom functions of one source text, in source order. */
function parseSource(text) {
  const re = /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  const found = [];
  for (const m of text.matchAll(re)) {
    if (!m[1].includes("@customfunction")) continue;
    const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trim());
    const description = [];
    const tags = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) tags[tags.length - 1] += ` ${line}`;
      else if (line !== "") description.push(line);
    }
    const id = tags.find((t) => t.startsWith("@customfunction"))?.split(/\s+/)[1] ?? m[2];
    if (description.length === 0) fail(`${id}: the JSDoc block has no description`);
    const docs = new Map();
    let result = "";
    for (const tag of tags) {
      const p = /^@param\s+(\w+)\s*(.*)$/.exec(tag);
      if (p) docs.set(p[1], p[2].trim());
      result = /^@returns\s*(.*)$/.exec(tag)?.[1].trim() ?? result;
    }
    if (result === "") fail(`${id}: the JSDoc block has no @returns text`);
    const parameters = splitTop(m[3]).map((decl) => {
      const d = /^(\w+)\??\s*:\s*([\s\S]+)$/.exec(decl);
      if (!d) fail(`${id}: cannot read the parameter "${decl}"`);
      const doc = docs.get(d[1]);
      if (!doc) fail(`${id}: @param ${d[1]} has no text`);
      docs.delete(d[1]);
      return { name: d[1], description: doc, ...metaType(`${id}.${d[1]}`, d[2]) };
    });
    if (docs.size > 0) fail(`${id}: @param ${[...docs.keys()][0]} is not a parameter`);
    const out = { description: result, ...metaType(`${id} result`, m[4]) };
    found.push({ id, name: id, description: description.join(" "), parameters, result: out });
  }
  return found;
}

function functionsJson(excel, check) {
  const source = readFileSync(join(excel, "src", "functions.ts"), "utf8");
  const list = parseSource(source);
  if (new Set(list.map((f) => f.id)).size !== list.length) fail("a function id is used twice");
  const want = `${JSON.stringify({ functions: list }, null, 2)}\n`;
  const file = join(excel, "generated", "functions.json");
  if (!check) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, want);
    return console.log(`wrote ${file} (${list.length} functions)`);
  }
  if (!existsSync(file)) fail(`${file} does not exist; run functions-json`);
  const [have, expect] = [readFileSync(file, "utf8").split("\n"), want.split("\n")];
  const i = expect.findIndex((line, n) => line !== have[n]);
  if (i < 0 && have.length === expect.length) {
    return console.log(`functions.json matches the JSDoc (${list.length} functions)`);
  }
  const at = i < 0 ? expect.length - 1 : i;
  const id = expect.slice(0, at + 1).findLast((l) => /^ {6}"id": /.test(l));
  fail(
    `functions.json differs at line ${at + 1}, function ${id?.split('"')[3] ?? "(none)"}\n` +
      `  expected: ${expect[at]}\n  found:    ${have[at] ?? "(end)"}`,
  );
}

/** Check that the tags nest and close. */
function checkWellFormed(xml) {
  const text = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  const tag = /<(\/?)([\w:.-]+)(?:[^>"']|"[^"]*"|'[^']*')*?(\/?)>/g;
  const stack = [];
  for (const m of text.matchAll(tag)) {
    if (m[3] === "/") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest.xml: </${m[2]}> does not match`);
  }
  if (stack.length > 0 || text.replace(tag, "").includes("<")) fail("manifest.xml: not well formed");
}

function checkManifest(excel) {
  const file = join(excel, "manifest.xml");
  if (!existsSync(file)) fail(`${file} does not exist`);
  const xml = readFileSync(file, "utf8");
  checkWellFormed(xml);
  const one = (re) => re.exec(xml)?.[1] ?? "";
  const guid = one(/<Id>([^<]*)<\/Id>/);
  if (!/^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(guid)) fail(`<Id> "${guid}" is no GUID`);
  const pkg = JSON.parse(readFileSync(join(excel, "package.json"), "utf8"));
  const version = one(/<Version>([^<]*)<\/Version>/);
  if (version !== `${pkg.version}.0`) fail(`Version "${version}" is not "${pkg.version}.0"`);
  const res = [...xml.matchAll(/<bt:(?:String|Url) id="([^"]+)" DefaultValue="([^"]*)"/g)];
  const values = new Map(res.map((m) => [m[1], m[2]]));
  for (const m of xml.matchAll(/resid="([^"]+)"/g)) {
    if (!values.has(m[1])) fail(`resid "${m[1]}" has no resource`);
  }
  if (values.get(one(/<Namespace resid="([^"]+)"/)) !== "QMC") fail("the namespace is not QMC");
  if (!/<Runtime [^>]*lifetime="long"/.test(xml)) fail('no Runtime with lifetime="long"');
  for (const set of ["CustomFunctionsRuntime", "SharedRuntime"]) {
    if (!xml.includes(`<Set Name="${set}" MinVersion="1.1"`)) fail(`no requirement ${set} 1.1`);
  }
  const urls = res.filter((m) => m[2].startsWith("http")).map((m) => m[2]);
  urls.push(one(/<SourceLocation DefaultValue="([^"]*)"/));
  for (const url of urls) {
    if (!url.startsWith(HOST) || !BUILT.includes(url.slice(HOST.length))) {
      fail(`"${url}" is not a file that the build writes`);
    }
  }
  console.log(`manifest.xml is valid (${urls.length} URLs, namespace QMC)`);
}

function run(command, args) {
  const r = spawnSync(command, args, { stdio: "inherit" });
  if (r.status !== 0) fail(`${command} exited with ${r.status}`);
}

function build(excel, out) {
  const repo = resolve(excel, "..");
  const copy = (from, to) => {
    mkdirSync(dirname(join(out, to)), { recursive: true });
    copyFileSync(from, join(out, to));
  };
  mkdirSync(out, { recursive: true });
  const options = ["--noEmit", "false", "--outDir", out, "--rootDir", repo];
  run("tsc", ["-p", join(excel, "tsconfig.json"), ...options]);
  copy(join(repo, "wasm", "js", "qmc.js"), "wasm/js/qmc.js");
  const wasm = join(repo, "target", "wasm", "ricemath_qmc_wasm.wasm");
  if (existsSync(wasm)) copy(wasm, "ricemath_qmc_wasm.wasm");
  else console.log(`SKIPPED: ${wasm} is not built; the module is not copied`);
  copy(join(excel, "src", "functions.html"), "functions.html");
  copy(join(excel, "generated", "functions.json"), "functions.json");
  copy(join(excel, "manifest.xml"), "manifest.xml");
  for (const file of [...BUILT, "manifest.xml"]) {
    if (!existsSync(join(out, file))) fail(`the build did not write ${file}`);
  }
  console.log(`built ${out}`);
}

const args = process.argv.slice(2);
const at = args.indexOf("--excel");
const excel = resolve(at < 0 ? join(dirname(fileURLToPath(import.meta.url)), "..") : args[at + 1]);
if (args[0] === "functions-json") functionsJson(excel, args.includes("--check"));
else if (args[0] === "check-manifest") checkManifest(excel);
else if (args[0] === "build" && args[1]) build(excel, resolve(args[1]));
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
