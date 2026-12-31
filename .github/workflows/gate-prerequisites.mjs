import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const script = fileURLToPath(import.meta.url);
const lint = fileURLToPath(new URL('../../tools/lint.sh', import.meta.url));
const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const tools = [
  'aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'gnat', 'gprbuild', 'gprls',
  'gnatformat', 'gnatcheck', 'gnatprove', 'node', 'qemu-aarch64', 'ruff', 'rustup',
  'staticcheck', 'tsc', 'python3', 'perl', 'perltidy', 'perlcritic', 'podchecker', 'prove',
  'R', 'Rscript', 'maturin', 'pyright', 'javac', 'java', 'javadoc', 'jar', 'dotnet',
  'mh_style', 'mh_lint', 'mh_metric', 'octave', 'mkoctfile', 'eslint', 'prettier',
  'x86_64-w64-mingw32-gcc', 'wine', 'pkg-config', 'kotlinc', 'php', 'swift',
  'bash', 'sh', 'dirname', 'find', 'sort', 'git', 'grep', 'awk', 'sed', 'diff',
  'cp', 'mkdir', 'mktemp', 'cat', 'env', 'nice', 'tee', 'tar', 'make', 'readelf',
  'readlink', 'uname', 'cut', 'touch', 'gofmt', 'nm', 'ar', 'basename', 'chmod', 'cmp',
];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function checkWorkflows(directory) {
  if (!directory || !readdirSync(directory).length) return;
  const pin = /^\s*(?:-\s+)?uses:\s+[\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[0-9a-fA-F]{40} # \S.*$/;
  for (const name of readdirSync(directory).filter((name) => name.endsWith('.yml'))) {
    const text = readFileSync(join(directory, name), 'utf8');
    const lines = text.split('\n');
    checkOfflineCargoFetch(text, name);
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s+)?uses:/.test(line) && !pin.test(line)) {
        throw new Error(`${name}:${index + 1}: workflow action must be pinned by full commit hash with a tag comment`);
      }
      if (/\bmacos-1[34]\b/.test(line)) {
        throw new Error(`${name}:${index + 1}: retired macOS runner (macos-13 or macos-14) must not be used; use macos-15-intel or macos-15`);
      }
    }
  }
}

function checkOfflineCargoFetch(text, name = 'workflow') {
  const jobs = text.split(/^  [\w-]+:\n/m).slice(1);
  for (const job of jobs) {
    if (!/--offline/.test(job) && !/csharp\/pack\.sh/.test(job)) continue;
    const steps = job.split(/^      - /m);
    for (let index = 0; index < steps.length; index += 1) {
      if (!/--offline/.test(steps[index]) && !/csharp\/pack\.sh/.test(steps[index])) continue;
      const fetchBeforeStep = steps.slice(0, index).some((step) => /cargo fetch --locked\b/.test(step));
      const fetchBeforeCommand = /cargo fetch --locked\b[\s\S]*?(?:--offline|csharp\/pack\.sh)/.test(steps[index]);
      assert.ok(fetchBeforeStep || fetchBeforeCommand, `${name}: cargo fetch --locked must precede offline Cargo use`);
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


  // Given the Maven release contract, check the repository-owned workflow without network access.
  const maven = readFileSync(new URL('maven.yml', import.meta.url), 'utf8');
  const cRelease = readFileSync(new URL('c-release.yml', import.meta.url), 'utf8');
  function nativeMatrix(text) {
    return [...text.matchAll(/target: (\S+)\n\s+os: (\S+)/g)].map((match) => match.slice(1));
  }
  // The wrappers ship the baseline archives of the five older targets; level builds and Windows on ARM64 are C-only.
  const wrapperMatrix = [...cRelease.matchAll(/target: (\S+)\n\s+os: (\S+)\n\s+shared: \S+\n\s+static: \S+\n\s+level: baseline/g)]
    .map((match) => match.slice(1)).filter(([target]) => target !== 'aarch64-pc-windows-msvc');
  test('Maven: tag-only publication, manual build, pinned repository-owned workflow', () => {
    assert.match(maven, /tags: \['v\*'\]/);
    assert.match(maven, /workflow_dispatch:/);
    const publish = maven.split('\n  publish:\n')[1];
    assert.match(publish, /needs: \[package, replay\]/);
    assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
    assert.match(publish, /environment: maven-central/);
    for (const line of maven.split('\n').filter((line) => /\buses:/.test(line))) {
      assert.match(line, /uses: [\w.-]+\/[\w.-]+@[a-f0-9]{40} # /);
      assert.doesNotMatch(line, /uses: ricemath\/|\/\.github\/workflows\//);
    }
    checkWorkflows(fileURLToPath(new URL('.', import.meta.url)));
  });
  test('Maven: native and replay matrices equal the C release matrix', () => {
    const expected = wrapperMatrix;
    assert.deepEqual(nativeMatrix(maven.split('\n  package:')[0]), expected);
    assert.deepEqual(nativeMatrix(maven.split('\n  replay:')[1].split('\n  publish:')[0]), expected);
    assert.match(maven, /path: java\/src\/main\/resources/);
    assert.match(maven, /--enable-native-access=ALL-UNNAMED -Djava.library.path= -cp/);
    assert.match(maven, /unset RICEMATH_QMC_LIB/);
  });
  test('Maven: missing credentials stop and existing versions skip publication', () => {
    const publish = maven.split('\n  publish:\n')[1];
    const python = publish.match(/python - <<'PY_CENTRAL'\n([\s\S]*?)          PY_CENTRAL/)[1]
      .split('\n').map((line) => line.replace(/^ {10}/, '')).join('\n');
    // Execute the actual preflight with a stub HTTP service; never contact Central or use credentials.
    const harness = `import os, urllib.request, urllib.error, tempfile\nfrom unittest.mock import patch\nfrom contextlib import nullcontext\n`;
    for (const [status, missing, expected, output] of [
      [200, false, 0, 'exists=true'], [404, false, 0, 'exists=false'],
      [503, false, 1, ''], [200, true, 1, ''],
    ]) {
      const code = harness + `\nwith tempfile.TemporaryDirectory() as root:
    os.environ['GITHUB_OUTPUT'] = root + '/output'
    os.environ['GITHUB_REF_NAME'] = 'v' + __import__('xml.etree.ElementTree', fromlist=['parse']).parse('java/pom.xml').getroot().findtext('{*}version')
    for name in ('CENTRAL_USERNAME', 'CENTRAL_PASSWORD', 'SIGNING_KEY', 'SIGNING_PASSPHRASE'): os.environ[name] = 'test-value'
    ${missing ? "del os.environ['CENTRAL_USERNAME']" : 'pass'}
    response = ${status === 200 ? 'nullcontext()' : `urllib.error.HTTPError('test', ${status}, 'test', None, None)`}
    with patch('urllib.request.urlopen', ${status === 200 ? 'return_value=response' : 'side_effect=response'}):
        exec(${JSON.stringify(python)})
    print(open(os.environ['GITHUB_OUTPUT']).read())
`;
      const result = spawnSync('python3', ['-I', '-c', code], { encoding: 'utf8', timeout: 5000 });
      assert.ifError(result.error);
      assert.equal(result.status, expected, result.stderr);
      assert.ok(result.stdout.includes(output), result.stdout);
      if (missing) assert.match(result.stderr, /publishing secret is not set: CENTRAL_USERNAME/);
    }
    assert.match(publish, /if: steps.central.outputs.exists == 'false'/);
    assert.match(publish, /cmp "java\/target\/ricemath-qmc-\$version.jar" "distribution\/ricemath-qmc-\$version.jar"/);
  });

  const nuget = readFileSync(new URL('nuget.yml', import.meta.url), 'utf8');
  test('NuGet: no publish job, no secret, read-only permissions, pinned actions, package replayed on each platform', () => {
    assert.match(nuget, /tags: \['v\*'\]/);
    assert.match(nuget, /workflow_dispatch:/);
    assert.doesNotMatch(nuget, /\n  publish:/);
    assert.doesNotMatch(nuget, /secrets\.|NUGET_API_KEY|environment:|dotnet nuget push|id-token/);
    assert.match(nuget, /\npermissions:\n  contents: read\n/);
    assert.doesNotMatch(nuget, /: write\b/);
    for (const line of nuget.split('\n').filter((line) => /\buses:/.test(line))) {
      assert.match(line, /uses: [\w.-]+\/[\w.-]+@[a-f0-9]{40} # /);
      assert.doesNotMatch(line, /uses: ricemath\/|\/\.github\/workflows\//);
    }
    const expected = wrapperMatrix;
    const [build, pack] = nuget.split('\n  package:');
    assert.deepEqual(nativeMatrix(build), expected);
    assert.deepEqual(pack.match(/os: \[([^\]]*)\]/)[1].split(', '), expected.map(([, os]) => os));
    assert.match(pack, /run: bash csharp\/pack\.sh target\/csharp\/native/);
    assert.match(pack, /uses: dtolnay\/rust-toolchain@[a-f0-9]{40} # [^\n]+\n\s+with:\n\s+toolchain: 1\.100\.1\n\s+- name: Fetch locked dependencies before packing\n\s+run: cargo fetch --locked/);
    assert.match(pack, /name: nuget-package\n\s+path: target\/csharp\/pkg\/\*\.nupkg/);
    checkOfflineCargoFetch(nuget, 'nuget.yml');
    const missingFetch = nuget.replace(/      - name: Fetch locked dependencies before packing\n        run: cargo fetch --locked\n/, '');
    assert.throws(() => checkOfflineCargoFetch(missingFetch, 'nuget.yml'), /cargo fetch --locked must precede/);
    checkWorkflows(fileURLToPath(new URL('.', import.meta.url)));
  });
  test('NuGet: pack.sh is a gate step and unsets the library override', () => {
    const gateSource = readFileSync(gate, 'utf8');
    assert.match(gateSource, /bash csharp\/pack\.sh \|\| fail /);
    const packSource = readFileSync(new URL('../../csharp/pack.sh', import.meta.url), 'utf8');
    assert.match(packSource, /unset RICEMATH_QMC_LIB/);
    assert.match(packSource, /dotnet pack csharp\/src\/RiceMath\.Qmc\.csproj .*-p:NativeDir=/);
  });

  test('Maven: gate rejects malformed, incomplete and mismatched POM metadata', (t) => {
    const root = temporary(t);
    mkdirSync(join(root, 'java'));
    copyFileSync(new URL('../../Cargo.toml', import.meta.url), join(root, 'Cargo.toml'));
    const original = readFileSync(new URL('../../java/pom.xml', import.meta.url), 'utf8');
    const gateSource = readFileSync(gate, 'utf8');
    const check = gateSource.match(/python3 -I - <<'PY_JAVA_POM'\n([\s\S]*?)PY_JAVA_POM/)[1];
    for (const [name, text, expected] of [
      ['valid', original, 0],
      ['malformed', '<project>', 1],
      ['version', original.replace(/<version>[^<]+<\/version>/, '<version>0.0.0</version>'), 1],
      ['developer', original.replace(/<developers>[\s\S]*?<\/developers>/, ''), 1],
      ['license', original.replace('<name>MIT</name>', '<name>Unknown</name>'), 1],
      ['sources', original.replace('<goal>jar-no-fork</goal>', '<goal>help</goal>'), 1],
      ['scm', original.replace(/<scm>[\s\S]*?<\/scm>/, ''), 1],
    ]) {
      writeFileSync(join(root, 'java/pom.xml'), text);
      const result = spawnSync('python3', ['-I', '-c', check], { cwd: root, encoding: 'utf8', timeout: 5000 });
      assert.ifError(result.error);
      assert.equal(result.status, expected, name + ': ' + result.stderr);
    }
  });

  const setupPath = new URL('gate-setup.sh', import.meta.url);
  const setupText = readFileSync(setupPath, 'utf8');
  const gateText = readFileSync(gate, 'utf8');
  const ciText = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
  const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
  // Given the shared gate image, setup and the workflow must not install any tool or language runtime.
  const installers = /\b(apt-get|apt|npm|pip3?|cpanm|cpan|alr|curl|wget|sudo|rustup|setup-node|setup-go|setup-python|dtolnay\/rust-toolchain)\b|go install|python3 -m pip|node-version|go-version|python-version|--component/;
  const withoutComments = (text) => text.split('\n').filter((line) => !line.trimStart().startsWith('#')).join('\n');

  test('Given the gate job, when checked, then it runs in the shared image by its sha256 digest', () => {
    assert.match(ciText, /^    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n/m);
    assert.deepEqual(ciText.match(/image: \S+/g), [`image: ${gateImage}`]);
  });

  test('Given the gate job, when checked, then the checkout has fetch-depth 0', () => {
    assert.match(ciText, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  });

  test('Given the gate job, when checked, then safe.directory is set for the workspace', () => {
    assert.match(ciText, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
  });

  test('Given the gate job, when checked, then it installs no tool and runs setup, prerequisites, then gate', () => {
    assert.doesNotMatch(withoutComments(ciText).replace(/image: \S+/, ''), installers);
    assert.match(ciText, /run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh\n/);
  });

  test('Given gate-setup.sh, when checked, then it installs no tool', () => {
    assert.doesNotMatch(withoutComments(setupText), installers);
    assert.doesNotMatch(withoutComments(setupText), /\bsudo\b|\binstall\b/);
  });


  // Given tracked lockfiles, execute setup without network and inspect each fetch argument.
  function runSetup(t, { failedTool, lockfiles } = {}) {
    const root = temporary(t);
    const bin = join(root, 'bin');
    const workflows = join(root, '.github/workflows');
    mkdirSync(bin);
    mkdirSync(workflows, { recursive: true });
    writeFileSync(join(workflows, 'gate-setup.sh'), setupText);
    const tracked = spawnSync('git', ['ls-files', '-z', '--', 'Cargo.lock', '**/Cargo.lock'], {
      cwd: fileURLToPath(new URL('../../', import.meta.url)), encoding: 'utf8', timeout: 5000,
    });
    assert.equal(tracked.status, 0, tracked.stderr);
    const locks = lockfiles ?? tracked.stdout.split('\0').filter(Boolean);
    const stubNames = new Set(['dirname', 'cargo', 'git']);
    for (const name of stubNames) {
      let body = `printf '%s\\n' '${name}'\nexit ${name === failedTool ? 23 : 0}`;
      if (name === 'git' && name !== failedTool) body = `printf '%s\\0' ${locks.map((lock) => `'${lock}'`).join(' ')}`;
      if (name === 'cargo' && name !== failedTool) body = 'printf "fetch:"; printf "<%s>" "$@"; printf "\\n"';
      if (name === 'dirname') body = 'printf "%s\\n" "${1%/*}"';
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    const result = spawnSync('/bin/bash', [join(workflows, 'gate-setup.sh')], {
      cwd: root, env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    return { result, locks };
  }

  test('Given each repository Cargo.lock, when setup runs, then its manifest is fetched with --locked', (t) => {
    const { result, locks } = runSetup(t);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(locks.includes('python/pyo3/Cargo.lock'));
    assert.deepEqual(result.stdout.split('\n').filter((line) => line.startsWith('fetch:')),
      locks.map((lock) => `fetch:<fetch><--locked><--manifest-path><${lock.replace(/Cargo.lock$/, 'Cargo.toml')}>`));
  });
  test('Given a new lockfile with spaces, when setup runs, then it fetches its own manifest', (t) => {
    const { result } = runSetup(t, { lockfiles: ['Cargo.lock', 'other workspace/Cargo.lock'] });
    assert.equal(result.status, 0, result.stderr);
    assert.ok(result.stdout.includes('<other workspace/Cargo.toml>'));
  });
  for (const failedTool of ['cargo', 'git']) {
    test(`Given ${failedTool} fails, when setup runs, then it fails before the gate`, (t) => {
      assert.equal(runSetup(t, { failedTool }).result.status, 23);
    });
  }

  function runGate(t, { missing, installed = targets, rustupFails = false, component, missingMany = [], failedProbe, missingJs, reviewBase, viaCommand = false } = {}) {
    const root = temporary(t);
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    for (const name of ['@types/node', 'typescript-eslint'].filter((name) => name !== missingJs)) {
      mkdirSync(join(root, '.local/share/ricemath-js-tools/node_modules', name), { recursive: true });
    }
    function stub(name, body) {
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    for (const name of tools) {
      if (name !== missing && !missingMany.includes(name)) stub(name, 'exit 0');
    }
    if (missing !== 'gprls') stub('gprls', `exit ${failedProbe === 'AUnit' ? 9 : 0}`);
    if (missing !== 'cargo') {
      stub('cargo', `if [[ "$1" == fetch ]]; then exit ${failedProbe === 'pyo3' ? 9 : 0}; fi
if [[ "$2" == --version ]]; then
  if [[ "$1" == '${component ?? ''}' ]]; then exit 9; fi
  exit 0
fi
echo 'unexpected cargo invocation' >&2
exit 73`);
    }
    for (const name of ['python3', 'perl', 'Rscript', 'php']) {
      if (name !== missing && !missingMany.includes(name)) {
        stub(name, `case "$*" in *'${failedProbe ?? '__never__'}'*) exit 9;; esac\n${name === 'python3' ? '[[ "$1" == -c ]] || { echo preflight-passed; exit 73; }' : ''}\nexit 0`);
      }
    }
    if (missing !== 'rustup') {
      stub('rustup', rustupFails ? 'exit 9' : `printf '%s\\n' '${installed.join('\n')}'`);
    }
    return spawnSync('/bin/bash', viaCommand ? ['-c', gateText, join(root, 'tools/gate.sh')] : ['tools/gate.sh'], {
      cwd: root, env: { HOME: root, PATH: bin, ...(reviewBase ? { SKYBUILD_REVIEW_BASE: reviewBase } : {}) }, encoding: 'utf8', timeout: 5000,
    });
  }

  function failsBeforeBuild(result, message) {
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(message), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  for (const missing of tools) {
    test(`missing tool ${missing} fails before cargo`, (t) => {
      failsBeforeBuild(runGate(t, { missing }), `MISSING TOOL: ${missing}`);
    });
  }
  for (const target of targets) {
    test(`missing target ${target} fails before cargo`, (t) => {
      failsBeforeBuild(runGate(t, { installed: targets.filter((value) => value !== target) }),
        `MISSING TOOL: ${target}`);
    });
  }
  test('rustup failure is explicit', (t) => {
    failsBeforeBuild(runGate(t, { rustupFails: true }), 'cannot list installed Rust targets');
  });
  for (const component of ['fmt', 'clippy']) {
    test(`missing cargo ${component} fails before builds`, (t) => {
      failsBeforeBuild(runGate(t, { component }), `MISSING TOOL: cargo ${component}`);
    });
  }

  test('Given all prerequisites, when the gate starts, then it reaches the first check', (t) => {
    const result = runGate(t);
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.equal(result.stdout.trim(), 'preflight-passed');
    assert.equal(result.stderr, '');
  });
  test('Given the gate is invoked with bash -c, when prerequisites pass, then it reaches the first check', (t) => {
    const result = runGate(t, { viaCommand: true });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.equal(result.stdout.trim(), 'preflight-passed');
    assert.equal(result.stderr, '');
  });
  test('Given a review base and a missing tool, when the gate runs, then preflight fails before scope selection', (t) => {
    failsBeforeBuild(runGate(t, { missing: 'gcc', reviewBase: '1'.repeat(40) }), 'MISSING TOOL: gcc');
  });
  test('Given no installed targets, when the gate starts, then it names every required target', (t) => {
    const result = runGate(t, { installed: [] });
    for (const name of targets) failsBeforeBuild(result, `MISSING TOOL: ${name}`);
  });
  test('Given no Ruff, when the lint standard runs, then it fails instead of omitting the Python check', (t) => {
    const root = temporary(t);
    const python = spawnSync('python3', ['-c', 'import sys; print(sys.executable)'], { encoding: 'utf8', timeout: 1000 });
    assert.equal(python.status, 0, python.stderr);
    const result = spawnSync(python.stdout.trim(), ['-I', fileURLToPath(new URL('../../tools/lint/check_lints.py', import.meta.url))], {
      env: { ...process.env, PATH: root }, encoding: 'utf8', timeout: 1000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stdout + result.stderr, /MISSING TOOL: ruff/);
  });
  test('Given several absent tools, when the gate starts, then it names all before a build', (t) => {
    const result = runGate(t, { missingMany: ['gcc', 'perltidy', 'swift'] });
    for (const name of ['gcc', 'perltidy', 'swift']) failsBeforeBuild(result, `MISSING TOOL: ${name}`);
  });
  for (const probe of ['venv', 'pytest', 'pip', 'FFI::Platypus', 'Test2::V0', 'testthat', 'codetools', 'pyo3', 'AUnit']) {
    test(`Given missing ${probe}, when the gate starts, then it fails before builds`, (t) => {
      failsBeforeBuild(runGate(t, { failedProbe: probe }), `MISSING TOOL: ${probe}`);
    });
  }
  for (const name of ['@types/node', 'typescript-eslint']) {
    test(`Given missing ${name}, when the gate starts, then it fails before builds`, (t) => {
      failsBeforeBuild(runGate(t, { missingJs: name }), `MISSING TOOL: ${name}`);
    });
  }
  for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
    test(`Given missing ${tool}, when the ${language} gate runs alone, then it exits 1`, (t) => {
      const root = temporary(t);
      mkdirSync(join(root, language));
      mkdirSync(join(root, 'bin'));
      writeFileSync(join(root, 'bin/dirname'), '#!/bin/bash\nprintf "%s\\n" "${1%/*}"\n', { mode: 0o755 });
      copyFileSync(new URL(`../../${language}/gate.sh`, import.meta.url), join(root, language, 'gate.sh'));
      const result = spawnSync('/bin/bash', [join(root, language, 'gate.sh')], {
        cwd: root, env: { HOME: root, PATH: join(root, 'bin') }, encoding: 'utf8', timeout: 1000,
      });
      failsBeforeBuild(result, `MISSING TOOL: ${tool}`);
    });
  }
  test('Given gate scripts, when searched, then none skips a missing tool', () => {
    assert.doesNotMatch(gateText, /SKIPPED/);
    for (const language of ['kotlin', 'php', 'swift', 'vb']) {
      const text = readFileSync(new URL(`../../${language}/gate.sh`, import.meta.url), 'utf8');
      assert.doesNotMatch(text, /SKIPPED/);
      assert.match(text, /MISSING TOOL:/);
    }
  });

  // Given release metadata, exercise the exact gate step against real and altered copies.
  const releaseCases = [
    ['real files pass', null, null, 0],
    ['filled doi in CITATION.cff fails', 'CITATION.cff', 'doi', 1],
    ['filled doi in .zenodo.json fails', '.zenodo.json', 'doi', 1],
    ['filled publication date fails', '.zenodo.json', 'publication_date', 1],
    ['filled creator orcid fails', '.zenodo.json', 'orcid', 1],
    ['filled citation orcid fails', 'CITATION.cff', 'orcid', 1],
    ['filled citation release date fails', 'CITATION.cff', 'date-released', 1],
    ['explicit empty citation fields pass', 'CITATION.cff', 'empty', 0],
    ['null citation doi fails', 'CITATION.cff', 'null', 1],
    ['mismatched title fails', '.zenodo.json', 'title', 1],
    ['incorrect license fails', '.zenodo.json', 'license', 1],
  ];
  for (const [name, changed, field, status] of releaseCases) {
    test(`release files: ${name}`, (t) => {
      const root = temporary(t);
      for (const name of ['CITATION.cff', '.zenodo.json']) {
        let contents = readFileSync(new URL(`../../${name}`, import.meta.url), 'utf8');
        if (name === changed) {
          if (name === '.zenodo.json') {
            const metadata = JSON.parse(contents);
            if (field === 'orcid') metadata.creators[0].orcid = 'filled';
            else metadata[field] = 'filled';
            contents = JSON.stringify(metadata);
          } else if (field === 'empty') {
            contents += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
          } else {
            contents += `\n${field === 'null' ? 'doi' : field}: ${field === 'null' ? 'null' : '"filled"'}\n`;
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
      assert.equal(result.status, status, result.stdout + result.stderr);
      if (status) assert.match(result.stderr, /release files:/);
    });
  }

  // Given a crate version and a Python version, run the exact version gate step.
  const versionCases = [['equal versions pass', '1.2.3', 0], ['a different version fails', '1.2.4', 1]];
  for (const [name, python, status] of versionCases) {
    test(`version check: ${name}`, (t) => {
      const root = temporary(t);
      mkdirSync(join(root, 'python'));
      writeFileSync(join(root, 'Cargo.toml'), '[package]\nversion = "1.2.3"\n');
      writeFileSync(join(root, 'python/pyproject.toml'), `[project]\nversion = "${python}"\n`);
      const source = readFileSync(gate, 'utf8');
      const marker = 'step "version: python/pyproject.toml equals the root Cargo.toml"\n';
      assert.ok(source.includes(marker), 'gate must compare the versions');
      const command = source.split(marker)[1].split('\nstep ')[0];
      const result = spawnSync('/bin/bash', ['-ec', command], {
        cwd: root, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, status, result.stdout + result.stderr);
      if (status) assert.match(result.stderr, /version: python\/pyproject\.toml has 1\.2\.4/);
    });
  }

  // Exercise the package runner with a stub cargo to verify environment isolation without rebuilding the crate.
  for (const repoTests of [undefined, '1']) {
    test(`Given RICEMATH_REPO_TESTS=${repoTests ?? 'unset'}, when package tests run, then cargo sees standalone mode`, (t) => {
      const root = temporary(t);
      const bin = join(root, 'bin');
      mkdirSync(bin);
      mkdirSync(join(root, 'target/package'), { recursive: true });
      mkdirSync(join(root, 'ricemath-qmc-test'));
      writeFileSync(join(root, 'ricemath-qmc-test/Cargo.toml'), '# package runner test\n');
      const archive = spawnSync('tar', ['-czf', 'target/package/ricemath-qmc-test.crate', 'ricemath-qmc-test'], {
        cwd: root, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(archive.error);
      assert.equal(archive.status, 0, archive.stderr);
      writeFileSync(join(bin, 'cargo'), `#!/bin/bash
case "$1" in
  package)
    shift
    target_dir=
    while (( $# )); do
      if [[ "$1" == --target-dir ]]; then target_dir="$2"; shift; fi
      shift
    done
    [[ -n "$target_dir" ]] || { echo 'missing packaging target directory' >&2; exit 1; }
    mkdir -p "$target_dir/package"
    cp target/package/ricemath-qmc-test.crate "$target_dir/package/"
    ;;
  test)
    [[ ! -v RICEMATH_REPO_TESTS ]] || { echo 'repository flag leaked into package tests' >&2; exit 1; }
    for tool in python3 node git; do
      if "$tool" --version >/dev/null 2>&1; then exit 1; fi
    done
    case " $* " in
      *' --no-default-features '*) echo 'standalone mode: no_std';;
      *) echo 'standalone mode: std';;
    esac
    echo 'test result: ok. 1 passed';;
  *) exit 1;;
esac
`, { mode: 0o755 });
      const env = { ...process.env, PATH: `${bin}:${process.env.PATH}` };
      delete env.RICEMATH_REPO_TESTS;
      if (repoTests !== undefined) env.RICEMATH_REPO_TESTS = repoTests;
      const result = spawnSync('/bin/bash', [fileURLToPath(new URL('../../tools/package_test.sh', import.meta.url))], {
        cwd: root, env, encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, 0, result.stdout + result.stderr);
      assert.deepEqual(result.stdout.match(/standalone mode: \w+/g), [
        'standalone mode: std', 'standalone mode: no_std',
      ]);
      assert.match(result.stdout, /package test: unpacked crate passed \(std and no_std; no python3, node or git\)/);
    });
  }

  // Given a stub cargo that prints a file list, run the exact crates.io package gate step.
  let repositoryList;
  function packageList() {
    if (repositoryList === undefined) {
      const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
        cwd: fileURLToPath(new URL('../../', import.meta.url)), encoding: 'utf8', timeout: 60000,
      });
      assert.ifError(listed.error);
      assert.equal(listed.status, 0, listed.stderr);
      repositoryList = listed.stdout.split('\n').filter(Boolean);
    }
    return repositoryList;
  }
  const packageCases = [
    ['the list of this repository passes', (list) => list, 0, null],
    ['an extra path fails', (list) => [...list, 'tools/gate.sh'], 1, /not allowed.*tools\/gate\.sh/],
    ['a missing LICENSE-MIT fails', (list) => list.filter((path) => path !== 'LICENSE-MIT'), 1, /missing.*LICENSE-MIT/],
    ['a failing cargo fails', null, 1, /cargo package --list failed/],
  ];
  for (const [name, edit, failure, message] of packageCases) {
    test(`crates.io package: ${name}`, (t) => {
      const root = temporary(t);
      const bin = join(root, 'bin');
      mkdirSync(bin);
      const body = edit ? `cat <<'LIST'\n${edit(packageList()).join('\n')}\nLIST` : 'echo broken >&2\nexit 1';
      writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      const source = readFileSync(gate, 'utf8');
      const marker = 'step "crates.io package: file list and size"\n';
      assert.ok(source.includes(marker), 'gate must check the crates.io package');
      const command = source.split(marker)[1].split('\nstep ')[0];
      const result = spawnSync('/bin/bash', ['-ec', command], {
        cwd: root, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
        encoding: 'utf8', timeout: 10000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, failure ? 1 : 0, result.stdout + result.stderr);
      if (message) assert.match(result.stderr, message);
      else assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
    });
  }

  function checkReleaseWorkflow(workflow) {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
    assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
    assert.doesNotMatch(workflow, /secrets\./);
    const [check, publish] = workflow.split('\n  publish-crate:\n');
    assert.ok(publish, 'release.yml must have the job publish-crate');
    assert.doesNotMatch(check, /tools\/gate\.sh|id-token/);
    assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
    assert.match(check, /- run: cargo package --locked/);
    assert.match(publish, /^    needs: check$/m);
    assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    assert.match(publish, /^    environment: crates-io$/m);
    assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
    assert.match(workflow, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-qmc$/m);
    assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
    assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v\S+/);
    const steps = publish.split(/^      - /m).slice(1);
    const publishSteps = steps.filter((step) => /^run: cargo publish --locked$/m.test(step));
    assert.equal(publishSteps.length, 1, 'publish-crate must have exactly one publish step');
    assert.match(publishSteps[0], /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
    for (const line of workflow.split('\n').filter((line) => /^\s*(?:-\s+)?uses:/.test(line))) {
      assert.match(line, /@[0-9a-f]{40} # \S+$/);
    }
  }

  const releaseWorkflow = readFileSync(new URL('release.yml', import.meta.url), 'utf8');
  test('Given the release workflow, when checked, then it publishes by trusted publishing without a stored token', () => {
    checkReleaseWorkflow(releaseWorkflow);
  });

  const storedToken = releaseWorkflow.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  test('Given a stored registry token in the release workflow, when checked, then it fails', () => {
    assert.notEqual(storedToken, releaseWorkflow);
    assert.throws(() => checkReleaseWorkflow(storedToken));
  });

  const gateInCheck = releaseWorkflow.replace('      - run: cargo fetch --locked', '      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked');
  test('Given tools/gate.sh in the check job, when checked, then it fails', () => {
    assert.notEqual(gateInCheck, releaseWorkflow);
    assert.throws(() => checkReleaseWorkflow(gateInCheck));
  });


  for (const lintStatus of [0, 7]) {
    test(`Go lint waits for another runner and preserves exit status ${lintStatus}`, (t) => {
      const root = temporary(t);
      mkdirSync(join(root, 'go'));
      const lines = readFileSync(lint, 'utf8').split('\n');
      const found = lines.find((line) => line.includes('golangci-lint run '));
      const command = found && `(cd go && ${found.slice(found.indexOf('golangci-lint run '))}`;
      const cache = lines.map((line) => line.trim()).find((line) => line.startsWith('export XDG_CACHE_HOME='));
      assert.ok(command, 'gate must run golangci-lint');
      assert.ok(cache, 'gate must use a writable cache in this checkout');
      writeFileSync(join(root, 'golangci-lint'), `#!/bin/bash
if [[ "$XDG_CACHE_HOME" != '${root}/target/gate-cache' ]]; then exit 8; fi
if [[ "$*" != 'run --allow-serial-runners --build-tags ricemath_capi ./...' ]]; then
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
    ['retired runner macos-13', '    runs-on: macos-13', 1],
    ['retired runner macos-14 in matrix', '          - os: macos-14', 1],
    ['current runner macos-15', '    runs-on: macos-15', 0],
    ['current runner macos-15-intel', '    runs-on: macos-15-intel', 0],
  ]) {
    test(`workflow check: ${name}`, (t) => {
      const root = temporary(t);
      if (line) writeFileSync(join(root, 'ci.yml'), `${line}\n`);
      const result = spawnSync(process.execPath, [script, '--check-workflows', root], {
        encoding: 'utf8', timeout: 5000,
      });
      assert.ifError(result.error);
      assert.equal(result.status, status, result.stderr);
      if (status) assert.match(result.stderr, /must be pinned by full commit hash|retired macOS runner/);
    });
  }
  test('workflow check: absent folder', (t) => {
    const result = spawnSync(process.execPath, [script, '--check-workflows', join(temporary(t), 'absent')], {
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
  });
}
