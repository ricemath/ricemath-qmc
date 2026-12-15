import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const EXCEL = new URL("..", import.meta.url).pathname;
const TOOL = join(EXCEL, "tools", "addin.mjs");

/** Run the tool on a scratch copy of its inputs; `edit` changes one file first. */
async function run(command: string[], edit?: [string, (text: string) => string]) {
  const dir = await mkdtemp(join(tmpdir(), "addin-"));
  try {
    for (const name of ["src", "generated", "manifest.xml", "package.json"]) {
      await cp(join(EXCEL, name), join(dir, name), { recursive: true });
    }
    if (edit) {
      const file = join(dir, edit[0]);
      const text = await readFile(file, "utf8");
      assert.notEqual(edit[1](text), text, "the edit changed nothing");
      await writeFile(file, edit[1](text));
    }
    const r = spawnSync("node", [TOOL, ...command, "--excel", dir], { encoding: "utf8" });
    return { status: r.status, output: r.stdout + r.stderr };
  } finally {
    await rm(dir, { recursive: true });
  }
}

const CHECK = ["functions-json", "--check"];
const MANIFEST = ["check-manifest"];
const manifest = (from: string, to: string): [string, (text: string) => string] => [
  "manifest.xml",
  (text) => text.replace(from, to),
];

test("functions-json --check and check-manifest pass on the head", async () => {
  assert.equal((await run(CHECK)).status, 0);
  assert.equal((await run(MANIFEST)).status, 0);
});

test("one changed @param makes --check fail and name the function", async () => {
  const edit: [string, (text: string) => string] = [
    "src/functions.ts",
    (text) => text.replace(" * @param j Dimension index", " * @param j A new text"),
  ];
  const r = await run(CHECK, edit);
  assert.notEqual(r.status, 0);
  assert.match(r.output, /DIMENSION_SEED/);
});

test("a @param without text fails and names the function", async () => {
  const blank = (t: string) => t.replace(/ \* @param j D.*\n/, " * @param j\n");
  const r = await run(CHECK, ["src/functions.ts", blank]);
  assert.notEqual(r.status, 0);
  assert.match(r.output, /DIMENSION_SEED: @param j has no text/);
});

test("a wrong namespace, version or resource fails check-manifest", async () => {
  const cases: [string, string, RegExp][] = [
    ['DefaultValue="QMC"', 'DefaultValue="OTHER"', /namespace/],
    ["<Version>0.1.0.0<", "<Version>0.2.0.0<", /Version/],
    ["3000/functions.json", "3000/missing.json", /missing\.json/],
  ];
  for (const [from, to, message] of cases) {
    const r = await run(MANIFEST, manifest(from, to));
    assert.notEqual(r.status, 0, from);
    assert.match(r.output, message);
  }
});

test("the map of register.ts holds every id of functions.json and no other", async () => {
  const source = await readFile(join(EXCEL, "src", "register.ts"), "utf8");
  const keys = [...source.matchAll(/^ {2}(\w+): functions\.(\w+),$/gm)].map((m) => {
    assert.equal(m[1], m[2], "a map key and its function differ");
    return m[1];
  });
  const text = await readFile(join(EXCEL, "generated", "functions.json"), "utf8");
  const json = JSON.parse(text) as { functions: { id: string }[] };
  assert.deepEqual([...keys].sort(), json.functions.map((f) => f.id).sort());
});
