import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const script = fileURLToPath(import.meta.url);
const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'node', 'ruff', 'rustup',
  'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf'];

function checkWorkflows(directory) {
  if (!directory || !readdirSync(directory).length) return;
  const pin = /^\s*(?:-\s+)?uses:\s+[\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[0-9a-fA-F]{40} # \S.*$/;
  for (const name of readdirSync(directory).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(join(directory, name), 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s+)?uses:/.test(line) && !pin.test(line)) {
        throw new Error(`${name}:${index + 1}: workflow action must be pinned by full commit hash with a tag comment`);
      }
    }
  }
}

if (process.argv[2] === '--check-workflows') {
  try {
    checkWorkflows(process.argv[3]);
  } catch (error) {
    if (error.code !== 'ENOENT') {
      console.error(error.message);
      process.exitCode = 1;
    }
  }
} else {
  function temporary(t) {
    const root = mkdtempSync(join(tmpdir(), 'qmc-gate-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    return root;
  }

  function runGate(t, { missing, installed = targets, rustupFails = false, component } = {}) {
    const root = temporary(t);
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    function stub(name, body) {
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    stub('dirname', 'printf "%s\\n" "${1%/*}"');
    for (const name of tools) {
      if (name !== missing) stub(name, 'exit 0');
    }
    if (missing !== 'cargo') {
      stub('cargo', `if [[ "$2" == --version ]]; then
  if [[ "$1" == '${component ?? ''}' ]]; then exit 9; fi
  exit 0
fi
echo 'unexpected cargo invocation' >&2
exit 73`);
    }
    if (missing !== 'rustup') {
      stub('rustup', rustupFails ? 'exit 9' : `printf '%s\\n' '${installed.join('\n')}'`);
    }
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: root, env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
  }

  function failsBeforeBuild(result, message) {
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  for (const missing of tools) {
    test(`missing tool ${missing} fails before cargo`, (t) => {
      failsBeforeBuild(runGate(t, { missing }), `required tool ${missing} is not installed`);
    });
  }
  for (const target of targets) {
    test(`missing target ${target} fails before cargo`, (t) => {
      failsBeforeBuild(runGate(t, { installed: targets.filter((value) => value !== target) }),
        `required Rust target ${target} is not installed (rustup target add ${target})`);
    });
  }
  test('rustup failure is explicit', (t) => {
    failsBeforeBuild(runGate(t, { rustupFails: true }), 'cannot list installed Rust targets');
  });
  for (const component of ['fmt', 'clippy']) {
    test(`missing cargo ${component} fails before builds`, (t) => {
      failsBeforeBuild(runGate(t, { component }), `required cargo ${component} component is not installed`);
    });
  }

  // Given release metadata, exercise the exact gate step against real and altered copies.
  for (const filled of [null, 'CITATION.cff', '.zenodo.json']) {
    test(`release files: ${filled ? `filled doi in ${filled} fails` : 'real files pass'}`, (t) => {
      const root = temporary(t);
      for (const name of ['CITATION.cff', '.zenodo.json']) {
        let contents = readFileSync(new URL(`../../${name}`, import.meta.url), 'utf8');
        if (name === filled) {
          if (name === '.zenodo.json') {
            const metadata = JSON.parse(contents);
            metadata.doi = 'filled';
            contents = JSON.stringify(metadata);
          } else {
            contents += '\ndoi: "filled"\n';
          }
        }
        writeFileSync(join(root, name), contents);
      }
      const source = readFileSync(gate, 'utf8');
      const marker = 'step "release files: CITATION.cff and .zenodo.json"\n';
      assert.ok(source.includes(marker), 'gate must validate release files');
      const command = source.split(marker)[1].split('\nstep ')[0];
      const result = spawnSync('/bin/bash', ['-ec', command], {
        cwd: root, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, filled ? 1 : 0, result.stdout + result.stderr);
      if (filled) assert.match(result.stderr, /doi must be empty/);
    });
  }

  for (const lintStatus of [0, 7]) {
    test(`Go lint waits for another runner and preserves exit status ${lintStatus}`, (t) => {
      const root = temporary(t);
      mkdirSync(join(root, 'go'));
      const lines = readFileSync(gate, 'utf8').split('\n');
      const command = lines.find((line) => line.includes('(cd go && golangci-lint run '));
      const cache = lines.find((line) => line.startsWith('export XDG_CACHE_HOME='));
      assert.ok(command, 'gate must run golangci-lint');
      assert.ok(cache, 'gate must use a writable cache in this checkout');
      writeFileSync(join(root, 'golangci-lint'), `#!/bin/bash
if [[ "$XDG_CACHE_HOME" != '${root}/target/gate-cache' ]]; then exit 8; fi
if [[ "$*" != 'run --allow-serial-runners ./...' ]]; then
  echo 'parallel golangci-lint is running' >&2
  exit 3
fi
exit ${lintStatus}
`, { mode: 0o755 });
      const result = spawnSync('/bin/bash', ['-ec', `${cache}\n${command}`], {
        cwd: root, env: { PATH: root }, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, lintStatus, result.stderr);
    });
  }

  for (const [name, line, status] of [
    ['unpinned action', '      - uses: actions/checkout@v4', 1],
    ['pinned action', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2', 0],
    ['unpinned action without list marker', '        uses: actions/checkout@v4', 1],
    ['pin without tag', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683', 1],
    ['no workflows', null, 0],
  ]) {
    test(`workflow check: ${name}`, (t) => {
      const root = temporary(t);
      if (line) writeFileSync(join(root, 'ci.yml'), `${line}\n`);
      const result = spawnSync(process.execPath, [script, '--check-workflows', root], {
        encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, status, result.stderr);
      if (status) assert.match(result.stderr, /must be pinned by full commit hash/);
    });
  }
  test('workflow check: absent folder', (t) => {
    const result = spawnSync(process.execPath, [script, '--check-workflows', join(temporary(t), 'absent')], {
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
  });
}
