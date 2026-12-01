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
- Speed is not measured. PLAN.md estimates about 100 000 exact-core steps for a
  dimension-1000 Halton point.
- The `thumbv7em-none-eabihf` no_std build is skipped when the target is unavailable;
  the gate also tests no_std mode on the host.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but no
  Rust 1.85 toolchain build is established by that check.
- No CI workflow exists; adding one remains an owner step.
- The seed's missing-function tolerance item is resolved: all release functions are
  implemented and their measured validation report is checked by the gate.

## Package contents

The list below is the stdout of `cargo package --offline --locked --list --allow-dirty`
run for this release preparation. Cargo normalizes Cargo.toml and includes Cargo.toml.orig.
