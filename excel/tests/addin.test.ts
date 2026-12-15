import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const EXCEL = new URL("..", import.meta.url).pathname;
const TOOL = join(EXCEL, "tools", "addin.mjs");

/** A copy of the files that the tool reads, in a scratch folder. */
async function scratch(): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), "addin-"));
  await cp(join(EXCEL, "src"), join(dir, "src"), { recursive: true });
  await cp(join(EXCEL, "generated"), join(dir, "generated"), { recursive: true });
  for (const file of ["manifest.xml", "package.json"]) await cp(join(EXCEL, file), join(dir, file));
  return dir;
}

function tool(dir: string, ...args: string[]): { status: number | null; output: string } {
  const r = spawnSync("node", [TOOL, ...args, "--excel", dir], { encoding: "utf8" });
  return { status: r.status, output: r.stdout + r.stderr };
}

/** The ids of functions.json. */
async function ids(): Promise<string[]> {
  const text = await readFile(join(EXCEL, "generated", "functions.json"), "utf8");
  const json = JSON.parse(text) as { functions: { id: string }[] };
  return json.functions.map((f) => f.id);
}

test("functions-json --check passes on the head", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const r = tool(dir, "functions-json", "--check");
  assert.equal(r.status, 0, r.output);
  assert.ok((await ids()).length > 0);
});

test("one changed @param makes --check fail and name the function", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const file = join(dir, "src", "functions.ts");
  const source = await readFile(file, "utf8");
  const changed = source.replace(
    " * @param j ",
    " * @param j A changed text that the generated file does not hold. ",
  );
  assert.notEqual(changed, source);
  await writeFile(file, changed);
  const r = tool(dir, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /DIMENSION_SEED/);
});

test("a @param without text fails and names the function", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const file = join(dir, "src", "functions.ts");
  const source = await readFile(file, "utf8");
  await writeFile(file, source.replace(/ \* @param j .*\n/, " * @param j\n"));
  const r = tool(dir, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /DIMENSION_SEED.*@param j/);
});

test("check-manifest passes on the manifest", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const r = tool(dir, "check-manifest");
  assert.equal(r.status, 0, r.output);
});

test("a wrong namespace fails check-manifest", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const file = join(dir, "manifest.xml");
  const xml = await readFile(file, "utf8");
  await writeFile(file, xml.replace('DefaultValue="QMC"', 'DefaultValue="OTHER"'));
  const r = tool(dir, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /namespace/);
});

test("a resource that the build does not write fails check-manifest", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const file = join(dir, "manifest.xml");
  const xml = await readFile(file, "utf8");
  await writeFile(file, xml.replace("localhost:3000/functions.json", "localhost:3000/missing.json"));
  const r = tool(dir, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /missing\.json/);
});

test("a wrong version fails check-manifest", async (t) => {
  const dir = await scratch();
  t.after(() => rm(dir, { recursive: true }));
  const file = join(dir, "manifest.xml");
  const xml = await readFile(file, "utf8");
  await writeFile(file, xml.replace("<Version>0.1.0.0<", "<Version>0.2.0.0<"));
  const r = tool(dir, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /Version/);
});

test("the map of register.ts holds every id of functions.json and no other", async () => {
  const source = await readFile(join(EXCEL, "src", "register.ts"), "utf8");
  const keys = [...source.matchAll(/^ {2}([A-Z0-9_]+): functions\.([A-Z0-9_]+),$/gm)].map((m) => {
    assert.equal(m[1], m[2], "a map key and its function differ");
    return m[1];
  });
  assert.deepEqual([...keys].sort(), [...(await ids())].sort());
  assert.equal(new Set(keys).size, keys.length);
});
