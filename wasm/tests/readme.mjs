// README test: node --test wasm/tests/readme.mjs
// Runs each js example block of wasm/js/README.md on the built package and compares its output with the
// text block after it. Checks the section order, the links and the repository name.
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

const SECTIONS = ["# @ricemath/qmc", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
  "## Accuracy", "## Release notes", "## Help", "## Technical notes"];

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

/** Pairs of a js block and the text block right after it: line, code, expected. */
function exampleBlocks() {
  const out = [];
  for (let k = 0; k < lines.length; k++) {
    if (lines[k].trim() !== "```js") continue;
    const ind = lines[k].length - lines[k].trimStart().length;
    const close = lines.findIndex((l, j) => j > k && l.trim() === "```");
    if (lines[close + 1].trim() !== "" || lines[close + 2]?.trim() !== "```text") continue;
    const end = lines.findIndex((l, j) => j > close + 2 && l.trim() === "```");
    out.push({
      line: k + 1,
      code: lines.slice(k + 1, close).map((l) => l.slice(ind)).join("\n"),
      expected: lines.slice(close + 3, end).map((l) => l.slice(ind)),
    });
  }
  return out;
}

test("sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test("every link is absolute https:// or a # link, and none names ricemath-qmc-rust", () => {
  const targets = linkTargets(readme);
  assert(targets.length > 0, "no link found");
  for (const t of targets) assert(t.startsWith("https://") || t.startsWith("#"), `bad link: ${t}`);
  assert.deepEqual(oldNameLines(readme), [], "lines name ricemath-qmc-rust");
});

test("a line that names ricemath-qmc-rust is found and named", () => {
  assert.deepEqual(oldNameLines("a\nsee ricemath-qmc-rust here\nb"), ["line 2: see ricemath-qmc-rust here"]);
  assert(linkTargets("[x](http://a) https://b").some((t) => !t.startsWith("https://")));
});

test("every js example prints the text block after it", { timeout: 55_000 }, (t) => {
  const wasm = [join(js, "qmc.wasm"), join(root, "target/wasm/ricemath_qmc_wasm.wasm")].find(existsSync);
  assert(wasm, "qmc.wasm missing: run wasm/build-npm.sh or the gate build step first");
  const blocks = exampleBlocks();
  assert(blocks.length >= 40, `only ${blocks.length} example blocks found`);

  const dir = mkdtempSync(join(tmpdir(), "qmc-readme-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const pkg = join(dir, "node_modules/@ricemath/qmc");
  mkdirSync(pkg, { recursive: true });
  writeFileSync(join(dir, "package.json"), '{"name":"app","private":true,"type":"module"}\n');
  for (const f of ["package.json", "qmc.js", "qmc.d.ts", "qmc.forms.js", "qmc.forms.d.ts"]) copyFileSync(join(js, f), join(pkg, f));
  copyFileSync(wasm, join(pkg, "qmc.wasm"));
  const prelude = 'import { load, QmcError, STATUS } from "@ricemath/qmc";\nconst qmc = await load();\n';
  for (const b of blocks) {
    const code = /^import /m.test(b.code) ? b.code : prelude + b.code;
    writeFileSync(join(dir, "example.mjs"), code + "\n");
    const out = execFileSync(process.execPath, ["example.mjs"], { cwd: dir, encoding: "utf8" });
    assert.deepEqual(out.trimEnd().split("\n"), b.expected, `example at README line ${b.line}`);
  }
});
