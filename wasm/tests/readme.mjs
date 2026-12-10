// README test: node --test wasm/tests/readme.mjs
// Runs the first "## Example (Node)" code block of wasm/js/README.md on the built package and compares
// its output with the expected output in the comments. Checks the section order, the links and the repository name.
import assert from "node:assert/strict";
import { test } from "node:test";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const js = join(root, "wasm/js");
const readme = readFileSync(join(js, "README.md"), "utf8");
const lines = readme.split("\n");

const SECTIONS = ["# @ricemath/qmc", "## Install", "## Example (Node)", "## Example (browser)", "## Functions",
  "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"];

/** Lines that name the old repository name: "line N: text". */
function oldNameLines(text) {
  return text.split("\n").flatMap((l, k) => (l.includes("ricemath-qmc-rust") ? [`line ${k + 1}: ${l}`] : []));
}

/** Link targets: markdown targets and bare URLs. */
function linkTargets(text) {
  const targets = [...text.matchAll(/\]\(([^)\s]*)\)/g)].map((m) => m[1]);
  for (const m of text.matchAll(/\b(?:https?|ftp|file):\/\/[^\s)>`"']*/g)) targets.push(m[0]);
  return targets;
}

test("sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test("every link starts with https:// and none names ricemath-qmc-rust", () => {
  const targets = linkTargets(readme);
  assert(targets.length > 0, "no link found");
  for (const t of targets) assert(t.startsWith("https://"), `link does not start with https://: ${t}`);
  assert.deepEqual(oldNameLines(readme), [], "lines name ricemath-qmc-rust");
});

test("a line that names ricemath-qmc-rust is found and named", () => {
  assert.deepEqual(oldNameLines("a\nsee ricemath-qmc-rust here\nb"), ["line 2: see ricemath-qmc-rust here"]);
  assert(linkTargets("[x](http://a) https://b").some((t) => !t.startsWith("https://")));
});

test("the first Node example prints the output of its comments", { timeout: 60_000 }, (t) => {
  const wasm = [join(js, "qmc.wasm"), join(root, "target/wasm/ricemath_qmc_wasm.wasm")].find(existsSync);
  assert(wasm, "qmc.wasm missing: run wasm/build-npm.sh or the gate build step first");
  const start = lines.indexOf("## Example (Node)");
  const open = lines.findIndex((l, k) => k > start && l === "```js");
  const close = lines.findIndex((l, k) => k > open && l === "```");
  assert(start >= 0 && open > start && close > open, "no js block in the Node example");
  const block = lines.slice(open + 1, close);
  const expected = block.flatMap((l) => (/^\s*\/\/ /.test(l) ? [l.replace(/^\s*\/\/ /, "")] : []));
  assert(expected.length > 0, "no expected output in the comments");

  const dir = mkdtempSync(join(tmpdir(), "qmc-readme-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const pkg = join(dir, "node_modules/@ricemath/qmc");
  mkdirSync(pkg, { recursive: true });
  writeFileSync(join(dir, "package.json"), '{"name":"app","private":true,"type":"module"}\n');
  for (const f of ["package.json", "qmc.js", "qmc.d.ts"]) copyFileSync(join(js, f), join(pkg, f));
  copyFileSync(wasm, join(pkg, "qmc.wasm"));
  writeFileSync(join(dir, "example.mjs"), block.join("\n") + "\n");
  const out = execFileSync(process.execPath, ["example.mjs"], { cwd: dir, encoding: "utf8" });
  assert.deepEqual(out.trimEnd().split("\n"), expected);
});
