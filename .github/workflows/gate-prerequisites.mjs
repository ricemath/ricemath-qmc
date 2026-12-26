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
  'aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'gnat', 'gprbuild', 'gprls',
  'gnatformat', 'gnatcheck', 'gnatprove', 'node', 'qemu-aarch64', 'ruff', 'rustup',
  'staticcheck', 'tsc',
];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf'];

function checkWorkflows(directory) {
  if (!directory || !readdirSync(directory).length) return;
  const pin = /^\s*(?:-\s+)?uses:\s+[\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[0-9a-fA-F]{40} # \S.*$/;
  for (const name of readdirSync(directory).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(join(directory, name), 'utf8').split('\n');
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
  test('NuGet: only a v* tag publishes, actions pinned, matrices equal the C release matrix', () => {
    assert.match(nuget, /tags: \['v\*'\]/);
    assert.match(nuget, /workflow_dispatch:/);
    const publish = nuget.split('\n  publish:\n')[1];
    assert.match(publish, /needs: \[package, replay\]/);
    assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
    assert.match(publish, /environment: nuget\n/);
    assert.equal(nuget.split('\n').filter((line) => /\bdotnet nuget push\b/.test(line)).length, 1);
    for (const line of nuget.split('\n').filter((line) => /\buses:/.test(line))) {
      assert.match(line, /uses: [\w.-]+\/[\w.-]+@[a-f0-9]{40} # /);
      assert.doesNotMatch(line, /uses: ricemath\/|\/\.github\/workflows\//);
    }
    const expected = wrapperMatrix;
    assert.deepEqual(nativeMatrix(nuget.split('\n  package:')[0]), expected);
    assert.deepEqual(nativeMatrix(nuget.split('\n  replay:')[1].split('\n  publish:')[0]), expected);
    assert.match(nuget, /unset RICEMATH_QMC_LIB/);
    checkWorkflows(fileURLToPath(new URL('.', import.meta.url)));
  });
  test('NuGet: a missing secret stops and an existing version skips the push', () => {
    const publish = nuget.split('\n  publish:\n')[1];
    const python = publish.match(/python3 - <<'PY_NUGET'\n([\s\S]*?)          PY_NUGET/)[1]
      .split('\n').map((line) => line.replace(/^ {10}/, '')).join('\n');
    // Run the real preflight with a stub HTTP service; never contact NuGet or use a key.
    for (const [status, missing, expected, output] of [
      [200, false, 0, 'exists=true'], [404, false, 0, 'exists=false'],
      [503, false, 1, ''], [200, true, 1, ''],
    ]) {
      const code = `import os, urllib.request, urllib.error, tempfile, tomllib
from unittest.mock import patch
from contextlib import nullcontext
with tempfile.TemporaryDirectory() as root:
    os.environ['GITHUB_OUTPUT'] = root + '/output'
    os.environ['GITHUB_REF_NAME'] = 'v' + tomllib.load(open('Cargo.toml', 'rb'))['package']['version']
    ${missing ? "os.environ.pop('NUGET_API_KEY', None)" : "os.environ['NUGET_API_KEY'] = 'test-value'"}
    response = ${status === 200 ? 'nullcontext()' : `urllib.error.HTTPError('test', ${status}, 'test', None, None)`}
    with patch('urllib.request.urlopen', ${status === 200 ? 'return_value=response' : 'side_effect=response'}):
        exec(${JSON.stringify(python)})
    print(open(os.environ['GITHUB_OUTPUT']).read())
`;
      const result = spawnSync('python3', ['-I', '-c', code], { encoding: 'utf8', timeout: 5000 });
      assert.ifError(result.error);
      assert.equal(result.status, expected, result.stderr);
      assert.ok(result.stdout.includes(output), result.stdout);
      if (missing) assert.match(result.stderr, /publishing secret is not set: NUGET_API_KEY/);
    }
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

  // Given the gate requirements, setup must supply each missing runner prerequisite.
  const setupRequirements = [
    ['wasm32-unknown-unknown', /rustup target add[^\n]*\bwasm32-unknown-unknown\b/],
    ['thumbv7em-none-eabihf', /rustup target add[^\n]*\bthumbv7em-none-eabihf\b/],
    ['gnat', /apt-get install[^\n]*\bgnat\b/],
    ['gprbuild', /apt-get install[^\n]*\bgprbuild\b/],
    ['gprls', /apt-get install[^\n]*\bgprbuild\b/],
    ['AUnit', /apt-get install[^\n]*\blibaunit22-dev\b/],
    ['gnatformat', /alr -n install[^\n]*\bgnatformat\b/],
    ['gnatcheck', /alr -n install[^\n]*\bgnatcheck\b/],
    ['gnatprove', /alr -n install[^\n]*\bgnatprove\b/],
    ['gfortran', /apt-get install[^\n]*\bgfortran\b/],
    ['cobc', /apt-get install[^\n]*\bgnucobol3?\b/],
    ['fpm', /fpm\/releases\/download\/v\d+\.\d+\.\d+\/fpm-\d+\.\d+\.\d+/],
    ['maturin', /\bmaturin==\d+\.\d+\.\d+\b/],
    ['pytest', /\bpytest==\d+\.\d+\.\d+\b/],
    ['setuptools', /\bsetuptools==\d+\.\d+\.\d+\b/],
    ['wheel', /\bwheel==\d+\.\d+\.\d+\b/],
    ['cpanm', /MIYAGAWA\/App-cpanminus-\d+\.\d+\.tar\.gz/],
    ['ruff', /\bruff==\d+\.\d+\.\d+\b/],
    ['FFI::Platypus', /\bFFI::Platypus@\d+\.\d+\b/],
    ['Test2::Suite', /\bTest2::Suite@\d+\.\d+\b/],
    ['perlcritic', /\bPerl::Critic@\d+\.\d+\b/],
    ['perltidy', /\bPerl::Tidy@\d+\b/],
    ['typescript', /\btypescript@\d+\.\d+\.\d+\b/],
    ['gofumpt', /mvdan\.cc\/gofumpt@v\d+\.\d+\.\d+/],
    ['goimports', /golang\.org\/x\/tools\/cmd\/goimports@v\d+\.\d+\.\d+/],
    ['staticcheck', /honnef\.co\/go\/tools\/cmd\/staticcheck@v\d+\.\d+\.\d+/],
    ['golangci-lint', /github\.com\/golangci\/golangci-lint\/v2\/cmd\/golangci-lint@v\d+\.\d+\.\d+/],
  ];
  function checkSetup(setup) {
    const commands = setup.split('\n').filter((line) => !line.trimStart().startsWith('#')).join('\n');
    const missing = setupRequirements.filter(([, pattern]) => !pattern.test(commands)).map(([name]) => name);
    assert.deepEqual(missing, [], `setup must install with fixed versions: ${missing.join(', ')}`);
  }

  test('Given the gate, when setup is checked, then all prerequisites are supplied', () => {
    checkSetup(setupText);
  });

  for (const [name, pattern] of setupRequirements) {
    test(`Given ${name} removed from setup, when checked, then it fails and names ${name}`, () => {
      assert.throws(() => checkSetup(setupText.replace(pattern, 'removed')), (error) => error.message.includes(name));
    });
  }

  // Given a new gate requirement, require an explicit provider instead of a silent skip.
  test('gate commands and imports have a setup or image provider', () => {
    const imageTools = new Set([
      'awk', 'basename', 'bash', 'c++', 'cc', 'clang-tidy', 'cmp', 'cp', 'cppcheck',
      'diff', 'dirname', 'find', 'g++', 'gcc', 'git', 'grep', 'make', 'mkdir', 'mktemp',
      'nice', 'perl', 'podchecker', 'prove', 'rm', 'sort', 'tar', 'test', 'env',
    ]);
    const providers = new Map([
      ['cargo', /rustup toolchain install 1\.100\.1/],
      ['rustup', /rustup toolchain install 1\.100\.1/],
      ['node', /node-version: '22\.22\.1'/],
      ['go', /go-version: '1\.26\.11'/],
      ['python3', /python-version: '3\.12\.12'/],
      ['aarch64-linux-gnu-gcc', /gcc-aarch64-linux-gnu/], ['qemu-aarch64', /qemu-user/],
      ['tsc', /typescript@/], ['perlcritic', /Perl::Critic@/],
      ['perltidy', /Perl::Tidy@/],
      ...setupRequirements.map(([name, pattern]) => [name, pattern]),
    ]);
    const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
    const declared = gateText.match(/^for tool in (.*); do$/m)[1].split(' ');
    const conditional = [...gateText.matchAll(/command -v ([\w+-]+)/g)].map((match) => match[1]);
    for (const tool of new Set([...declared, ...conditional, 'python3', 'perl', 'podchecker', 'prove'])) {
      if (imageTools.has(tool)) {
        assert.ok(setupText.includes(tool), `setup must check image tool ${tool}`);
      } else {
        assert.ok(providers.has(tool), `gate tool ${tool} needs a setup provider`);
        assert.match(setupText + workflow, providers.get(tool), `setup must supply ${tool}`);
      }
    }
    for (const target of new Set([...gateText.matchAll(/(?:require_target |--target |grep -qx )([a-z0-9]+(?:-[a-z0-9]+){2,})/g)]
      .map((match) => match[1]))) {
      assert.match(setupText, new RegExp(`rustup target add[^\n]*${target}`), `setup must add ${target}`);
    }
    for (const component of ['clippy', 'rustfmt']) {
      assert.match(workflow, new RegExp(`--component [^\n]*${component}`));
    }
    for (const module of ['venv', 'pytest', 'setuptools', 'wheel']) {
      assert.ok(setupText.includes(module), `setup must supply Python module ${module}`);
    }
    assert.match(setupText, /-MFFI::Platypus::Record/);
    assert.match(setupText, /-MFFI::Platypus::Buffer/);
    assert.match(setupText, /-MTest2::V0/);
  });

  test('each gate workflow uses the same pinned runtimes before setup', () => {
    for (const name of ['ci.yml']) {
      const workflow = readFileSync(new URL(name, import.meta.url), 'utf8');
      const gateJob = workflow.split('      - run: nice -n 10 tools/gate.sh')[0];
      assert.match(gateJob, /runs-on: ubuntu-24\.04/);
      assert.match(gateJob, /(?:toolchain: |rustup toolchain install )1\.100\.1/);
      assert.match(gateJob, /node-version: '22\.22\.1'/);
      assert.match(gateJob, /go-version: '1\.26\.11'/);
      assert.match(gateJob, /python-version: '3\.12\.12'/);
      assert.ok(gateJob.indexOf('python-version:') < gateJob.indexOf('run: bash .github/workflows/gate-setup.sh'));
    }
  });

  test('pinned Go tools are installed in the first tool directory used by the gate', () => {
    assert.match(setupText, /export GOBIN="\$HOME\/\.local\/bin"/);
    assert.match(setupText, /mkdir -p "\$GOBIN"/);
    assert.ok(setupText.indexOf('export GOBIN=') < setupText.indexOf('go install '));
    assert.match(gateText, /export PATH="\$HOME\/\.cargo\/bin:\$HOME\/\.local\/bin:/);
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
    const stubNames = new Set([
      ...setupText.match(/for tool in ([\s\S]*?); do/)[1].replaceAll('\\', '').split(/\s+/).filter(Boolean),
      'rustup', 'sudo', 'python3', 'cpanm', 'go', 'cargo', 'git', 'curl', 'chmod',
    ]);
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
  for (const failedTool of ['sudo', 'python3', 'cpan', 'cpanm', 'rustup', 'go', 'cargo', 'git']) {
    test(`Given ${failedTool} fails, when setup runs, then it fails before the gate`, (t) => {
      assert.equal(runSetup(t, { failedTool }).result.status, 23);
    });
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

  test('gate workflow runs setup, prerequisites, and gate on push and pull request', () => {
    const workflow = readFileSync(new URL('ci.yml', import.meta.url), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
    assert.match(workflow, /permissions:\n  contents: read\n/);
    assert.match(workflow, /runs-on: ubuntu-24\.04/);
    assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
    assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh/);
    checkWorkflows(fileURLToPath(new URL('.', import.meta.url)));
  });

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
