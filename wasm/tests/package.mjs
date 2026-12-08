// npm package test: node --test wasm/tests/package.mjs [fixture_results.tsv]
// Packs wasm/js/ with npm pack, installs the tarball offline into a temporary folder, imports
// @ricemath/qmc from there and checks load() (packaged module) and load(bytes) against a recorded result.
import assert from "node:assert/strict";
import { test } from "node:test";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const js = join(root, "wasm/js");
const fixture = process.argv.find((a) => a.endsWith(".tsv")) ?? join(root, "target/wasm/fixture_results.tsv");
const pkg = JSON.parse(readFileSync(join(js, "package.json"), "utf8"));
const npm = (args, cwd) => execFileSync("npm", args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

test("package.json is publishable", () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, "@ricemath/qmc");
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  assert.equal(pkg.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1]);
  assert.equal(pkg.repository.url, `git+${cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1]}.git`);
  assert.equal(pkg.repository.directory, "wasm/js");
  assert.deepEqual([...pkg.files].sort(),
    ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "README.md", "qmc.d.ts", "qmc.js", "qmc.wasm"]);
  assert.deepEqual(pkg.publishConfig, { access: "public" });
  assert.equal(pkg.engines.node, ">=22");
});

test("npm pack tarball installs offline; load() and load(bytes) give the recorded bits", { timeout: 60_000 }, async (t) => {
  for (const name of ["qmc.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert(existsSync(join(js, name)), `wasm/js/${name} missing: run wasm/build-npm.sh first`);
  }
  assert(existsSync(fixture), `${fixture} missing: the gate writes it (wasm example fixture_results)`);
  const dir = mkdtempSync(join(tmpdir(), "qmc-npm-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));

  const [packed] = JSON.parse(npm(["pack", "--json", "--pack-destination", dir], js));
  const listed = packed.files.map((f) => f.path).sort();
  assert(listed.includes("qmc.wasm"), "tarball lacks qmc.wasm");
  assert.deepEqual(listed, [...pkg.files, "package.json"].sort(), "tarball holds a file outside \"files\"");

  const app = join(dir, "app");
  execFileSync("mkdir", [app]);
  writeFileSync(join(app, "package.json"), '{"name":"app","private":true,"type":"module"}\n');
  npm(["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(dir, packed.filename)], app);
  const installed = join(app, "node_modules/@ricemath/qmc");
  const api = await import(pathToFileURL(join(installed, "qmc.js")).href);

  // One recorded row: the first f64 call with status 0.
  const row = readFileSync(fixture, "utf8").split("\n").map((l) => l.split("\t"))
    .find((f) => f[0] === "R" && f[1] === "f64" && f[6] === "0");
  assert(row, "no f64 row with status 0 in the fixture results");
  const [, , number, label, encoded, results] = row;
  const call = (m) => {
    const e = m.exports, args = encoded === "-" ? [] : encoded.split(",").map((x) => BigInt(`0x${x}`));
    const address = e.rm_qmc_wasm_args(args.length);
    let view = new DataView(e.memory.buffer);
    args.forEach((bits, k) => view.setBigUint64(address + 8 * k, bits, true));
    assert.equal(e.rm_qmc_wasm_call(Number(number)), 0, label);
    view = new DataView(e.memory.buffer);
    const base = e.rm_qmc_wasm_result_ptr();
    return Array.from({ length: e.rm_qmc_wasm_result_len() },
      (_, k) => view.getBigUint64(base + 8 * k, true).toString(16).padStart(16, "0")).join(",") || "-";
  };

  const packagedModule = await api.load();
  assert.equal(packagedModule.version, pkg.version);
  assert.equal(call(packagedModule), results, `load(): ${label}`);
  const fromBytes = await api.load(readFileSync(join(installed, "qmc.wasm")));
  assert.equal(call(fromBytes), results, `load(bytes): ${label}`);
  assert.deepEqual(fromBytes.functionNames, packagedModule.functionNames);
});
