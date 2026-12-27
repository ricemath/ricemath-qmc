# Release 0.1.0: owner checklist

Version 0.1.0 is prepared but not published. These are owner steps; this row runs no
publish command and makes no tag. The manifest still has `publish = false`.

1. Decide on the licence: owner decision D46 is open. The current metadata says
   `MIT OR Apache-2.0`; confirm or resolve it before publishing.
2. Review the package contents below. Fixtures were estimated at about 2.4 MB in the
   release task; the owner decides whether the package should hold them. Remove
   `publish = false` only when ready to publish.
3. Run `nice -n 10 tools/gate.sh`; require exit 0 and the last line `GATE GREEN`.
4. From a clean checkout, run `cargo package --offline --locked --list` and inspect
   the final file list again, including any packaging changes made by the owner.
5. Run `cargo publish --dry-run` and review its result.
6. Run `cargo publish` for the first release.
7. Tag the published release `v0.1.0`.

## Open points

- Joe-Kuo direction numbers wait for the owner's licence check. Their data was not read;
  release 0.1 uses the crate's own direction numbers.
- High-dimensional quality of the crate's own Sobol directions is not measured; only
  the net property of the first coordinates is checked.
- General performance is not established by the validation report. The checkout
  provides `examples/sobol_speed.rs` for a Sobol comparison, but no measurements are
  recorded here. PLAN.md estimates about 100 000 exact-core steps for a dimension-1000
  Halton point.
- The seed's microcontroller-build gap is resolved on this preparation host:
  the gate built `thumbv7em-none-eabihf` successfully and tested no_std mode on the host.
  Other hosts still skip the cross-build if the target is unavailable.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but no
  Rust 1.85 toolchain build is established by that check.
- The seed's missing-CI item is resolved: `.github/workflows/release-ci.yml` exists.
  Its platform results still need an owner-run record in `docs/platforms.md`.
- The seed's missing-function tolerance item is resolved: all release functions are
  implemented and their measured validation report is checked by the gate.

## Package contents

The list below is the stdout of `cargo package --offline --locked --list --allow-dirty`
run for this release preparation. Cargo normalizes Cargo.toml and includes Cargo.toml.orig.

Both `tests/fixtures/` and `tools/` are included, as the list shows. The fixture
files total 2,352,602 bytes (2.35 MB) in this checkout. The list also
includes the worker notes required for this run. The owner decides the final package
contents before publishing.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.github/workflows/release-ci.yml`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/platforms.md`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-f391f53f4b9e428c8b604672261e1832.md`
- `examples/sobol_speed.rs`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/centered_discrepancy.yaml`
- `spec/dimension_seed.yaml`
- `spec/halton.yaml`
- `spec/halton_points.yaml`
- `spec/hammersley.yaml`
- `spec/korobov.yaml`
- `spec/l2_star_discrepancy.yaml`
- `spec/lattice.yaml`
- `spec/leaped_halton.yaml`
- `spec/mix64.yaml`
- `spec/mixture_discrepancy.yaml`
- `spec/nth_prime.yaml`
- `spec/owen_scramble.yaml`
- `spec/owen_sobol.yaml`
- `spec/owen_van_der_corput.yaml`
- `spec/radical_inverse.yaml`
- `spec/radical_inverse_exact.yaml`
- `spec/scrambled_halton.yaml`
- `spec/shifted_lattice.yaml`
- `spec/sobol.yaml`
- `spec/sobol_table.yaml`
- `spec/sobol_u64.yaml`
- `spec/van_der_corput.yaml`
- `spec/wrap_around_discrepancy.yaml`
- `src/batch.rs`
- `src/discrepancy.rs`
- `src/discrepancy_periodic.rs`
- `src/error.rs`
- `src/exact.rs`
- `src/float.rs`
- `src/generated/primes.rs`
- `src/generated/sobol.rs`
- `src/halton.rs`
- `src/hash.rs`
- `src/lattice.rs`
- `src/lib.rs`
- `src/owen.rs`
- `src/owen_sobol.rs`
- `src/permuted.rs`
- `src/radical.rs`
- `src/sobol.rs`
- `src/sobol_table.rs`
- `tests/batch.rs`
- `tests/common/mod.rs`
- `tests/discrepancy.rs`
- `tests/discrepancy_periodic.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/discrepancy.tsv`
- `tests/fixtures/discrepancy_f32.tsv`
- `tests/fixtures/integers.tsv`
- `tests/fixtures/points.tsv`
- `tests/fixtures/points_f32.tsv`
- `tests/fixtures/sets.tsv`
- `tests/fixtures.rs`
- `tests/halton.rs`
- `tests/hash.rs`
- `tests/lattice.rs`
- `tests/owen.rs`
- `tests/owen_sobol.rs`
- `tests/permuted.rs`
- `tests/radical.rs`
- `tests/replay_guard.rs`
- `tests/sobol.rs`
- `tests/sobol_table.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/oracle.py`

## crates.io package

The `include` list of `Cargo.toml` holds the crate, the tests of its functions and the release
files. The gate step `crates.io package: file list and size` checks the list of
`cargo package --list --allow-dirty --offline`. Its output line on this repository:

    crates.io package: 85 files, archive 1965519 bytes

Extra paths of the include list: none. The tests of the crate's functions read data only under
`tests/` (`tests/data/`, `tests/fixtures/`). Tests left out of the package, because they read
files that are not in it:

- `tests/doc_examples.rs`: reads `docs/guide/`.
- `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py`.
- `tests/oracle_density.rs`: runs `tools/oracle/gen_fixtures.py`.
- `tests/sverif.rs`: reads `docs/sverif/` and `spec/`.
- `tests/wheel_licences.rs`: reads `.github/workflows/wheels.yml`.

Owner steps for trusted publishing, after the first publish by hand (remove `publish = false`
from `Cargo.toml` for that publish; with it, `cargo publish --dry-run` in `release.yml` fails):

1. crates.io, crate `ricemath-qmc`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-qmc-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: add the environment `crates-io` with required
   reviewers.
3. Push a tag `v<version>` equal to the version of `Cargo.toml`. The workflow publishes
   nothing for a version that is already on crates.io.

Proof, run once on 2026-12-07 (not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.88s``
- The packed crate (`target/package/ricemath-qmc-0.1.0.crate`, extracted to a new temporary
  folder outside the repository), `cargo test --offline`, last line:
  `all doctests ran in 0.86s; merged doctests compilation took 0.79s`. Every test passed
  (12 unit tests, 27 test files, 48 doc tests).
