import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const MARKER = "<!-- expected output of excel/examples/example.ts -->";

/** The text of the fenced block of a given language that follows a position of the document. */
function block(doc: string, language: string, from: number): string {
  const open = "```" + language + "\n";
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `no ${language} block after position ${String(from)}`);
  const end = doc.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `the ${language} block is not closed`);
  return doc.slice(start + open.length, end + 1);
}

const doc = await readFile(new URL("docs/excel.md", root), "utf8");

await test("the output of the example equals the block after the marker", (): void => {
  const wasm = process.env.RICEMATH_QMC_WASM;
  assert.ok(wasm !== undefined && wasm !== "", "RICEMATH_QMC_WASM is not set");
  const marker = doc.indexOf(MARKER);
  assert.ok(marker >= 0, "the marker line is missing from docs/excel.md");
  const expected = block(doc, "text", marker).split("\n");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { cwd: root, encoding: "utf8", timeout: 50000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const actual = result.stdout.split("\n");
  const count = Math.max(actual.length, expected.length);
  for (let i = 0; i < count; i += 1) {
    assert.equal(
      actual[i],
      expected[i],
      `docs/excel.md output line ${String(i + 1)} differs from the example`,
    );
  }
});

await test("the ts block of the document equals the source of the example", async (): Promise<void> => {
  const source = await readFile(new URL("excel/examples/example.ts", root), "utf8");
  assert.equal(block(doc, "ts", 0), source);
});

await test("the document names every id of functions.json", async (): Promise<void> => {
  const text = await readFile(new URL("excel/generated/functions.json", root), "utf8");
  const manifest = JSON.parse(text) as { functions: { id: string }[] };
  assert.ok(manifest.functions.length > 0);
  for (const { id } of manifest.functions) {
    assert.ok(doc.includes(`\`QMC.${id}\``), `docs/excel.md does not name QMC.${id}`);
  }
});

await test("the document has the user-page structure and no internal terms", (): void => {
  assert.ok(doc.startsWith("# "));
  assert.ok(doc.includes("\n**Languages:**"));
  let last = -1;
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    const at = doc.indexOf(`\n## ${heading}\n`);
    assert.ok(at > last, `missing or misplaced section: ${heading}`);
    last = at;
  }
  assert.ok(doc.includes("https://justanyone.com"));
  assert.ok(doc.trimEnd().endsWith("<!-- user-page -->"));
  for (const banned of [
    "## Status",
    "## Why this route",
    "## Lint and tests",
    "PLAN.md",
    "dev-0",
    "mutants",
    "fixture",
    "route O",
    "route X",
    "names no overlap",
    "TODO",
  ]) {
    assert.ok(!doc.includes(banned), `banned term: ${banned}`);
  }
});

await test("every function has its own section with the 7 fields", async (): Promise<void> => {
  const text = await readFile(new URL("excel/generated/functions.json", root), "utf8");
  const manifest = JSON.parse(text) as { functions: { id: string }[] };
  const parts = doc.split("\n### `");
  parts.shift();
  for (const { id } of manifest.functions) {
    const section = parts.find((p) => p.startsWith(`${id}\``));
    assert.ok(section !== undefined, `no ### section for ${id}`);
    const body = section.split("\n## ")[0] ?? section;
    for (const field of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(body.includes(`**${field}:**`), `${id} lacks **${field}:**`);
    }
    assert.ok(
      body.includes("| Name | Type | Unit | Meaning | Limits |"),
      `${id} lacks the inputs table`,
    );
  }
});
