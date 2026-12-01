# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or
when started by hand. To start it by hand, use
`gh workflow run release-ci.yml --ref <branch>` or choose **Run workflow** on
the repository's Actions page. The local check for every change remains
`tools/gate.sh`.

The workflow has three jobs:

- `gate` runs on `ubuntu-latest`. It fetches locked Cargo dependencies, runs
  `tools/gate.sh`, and checks that its final output line is `GATE GREEN`.
  It installs Rust with clippy, rustfmt, the thumbv7em and wasm32 targets,
  and Node.js 22. Other missing tools use the gate's own SKIPPED paths.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  When `capi/tests/smoke.c` exists, it builds `ricemath-qmc-capi` and compiles
  and runs the C smoke test with the platform compiler. Until then, those
  C smoke steps skip.
- `emulated` runs root crate release tests, including fixture replay with
  the spec tolerances, for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu` on `ubuntu-latest`. It uses cross-rs with
  QEMU user emulation inside cross's Docker images.

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository. No job publishes a package or creates a release.

The result table of each run is added to this page by hand after the run.
