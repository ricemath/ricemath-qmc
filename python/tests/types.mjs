// Copyright (c) 2026 Kevin J. Rice
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const marker = 'step "Python: public types are complete"\n';
const start = gate.indexOf(marker);
assert.ok(start >= 0, 'the Python gate requires a public type completeness step');
const step = gate.slice(start + marker.length).split('\nstep ')[0];
const helpers = gate.slice(gate.indexOf('fail()'), gate.indexOf('require_target()'));

function runStep(path) {
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nPATH="$1"\n${helpers}\n${step}`, 'types', path], {
    cwd: root, env: { ...process.env, PATH: path }, encoding: 'utf8', timeout: 10000,
  });
}

test('Given no pyright, when the Python type gate runs, then it fails with a clear error', () => {
  const empty = mkdtempSync(join(tmpdir(), 'qmc-no-pyright-'));
  const result = runStep(empty);
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required tool pyright is not installed/);
});

test('Given an incomplete type report, when the Python gate runs, then it fails', () => {
  const bin = mkdtempSync(join(tmpdir(), 'qmc-pyright-failure-'));
  writeFileSync(join(bin, 'pyright'), '#!/bin/bash\nprintf "%s\\n" "$@"\nexit 17\n', { mode: 0o755 });
  const result = runStep(bin);
  assert.ifError(result.error);
  assert.equal(result.status, 17);
  assert.equal(result.stdout, '--verifytypes\npyrmathqmc\n--ignoreexternal\n');
});

test('Given a function alias loses its annotation, when verifytypes runs, then it rejects the API', () => {
  const directory = mkdtempSync(join(tmpdir(), 'qmc-incomplete-types-'));
  const packageDir = join(directory, 'pyrmathqmc');
  cpSync(join(root, 'python/pyrmathqmc'), packageDir, { recursive: true });
  const entry = join(packageDir, '__init__.py');
  const source = readFileSync(entry, 'utf8');
  const changed = source.replace('halton_point: _Final =', 'halton_point =');
  assert.notEqual(source, changed);
  writeFileSync(entry, changed);
  const result = spawnSync('pyright', ['--verifytypes', 'pyrmathqmc', '--ignoreexternal', '--outputjson'], {
    cwd: directory, env: { ...process.env, PYTHONPATH: directory }, encoding: 'utf8', timeout: 20000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  const report = JSON.parse(result.stdout);
  assert.ok(report.typeCompleteness.completenessScore < 1);
  assert.ok(report.typeCompleteness.symbols.some((symbol) =>
    symbol.name === 'pyrmathqmc.halton_point' && !symbol.isTypeKnown));
});
