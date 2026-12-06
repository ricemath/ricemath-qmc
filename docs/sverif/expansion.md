# Expansion after release 0.1

This is a proposal, not a change to the release plan or authorization to implement it.
Evidence: `PLAN.md` scope, adjustments and later list; `PROVENANCE.md`; `docs/sverif/dod.md`
D1.6–D1.10, D5 and D6.6; `spec/*.yaml`; public signatures and re-exports in `src/`.
The four batch drafts below can be implemented from existing repository definitions without new research.
Other candidates have explicit research or owner decisions before implementation.

SKIPPED: pinned upstream scipy 1.16.3 documentation and adjacent module docstrings; this run permits
no network, so no download was attempted. The upstream names in `dod.md` are provisional, not
verified at the pinned version. No upstream code, direction-number data or external paper was read.
External citations retain `read: none` and `locator: missing`. No new source is admitted here.

## Scope reconciliation

The later list is historical. These are existing APIs, not expansion candidates:

| Later topic | Repository evidence | Original reason and whether it still holds |
|---|---|---|
| Uniform digit permutations | `spec/permuted_halton.yaml`, public `permuted_halton_point` | No source read; still true, but the crate now defines a shuffle for 54 primes. Generalized literature permutations remain separate. |
| Searched lattice vectors, embedded sequences | `spec/cbc_generator.yaml`, `spec/embedded_lattice.yaml` | No specific exclusion reason stated; implemented with bounded CBC and base-2 embedding. |
| Higher-order digital nets | `spec/interlaced_sobol.yaml` | No specific exclusion reason stated; implemented for interlacing factors 1..4. |
| Star discrepancy | `spec/star_discrepancy.yaml` | No specific exclusion reason stated; implemented only in 1D/2D. Higher dimensions remain a gap. |
| Python and other languages | `dod.md` D5, `PLAN.md` binding rows | Original sequencing is historical; bindings exist. This proposal estimates extensions of current surfaces. |

## Reading the estimates and sources

Every size is a count of medium rows, each bounded to 40 minutes of model writing plus separate testing.
A core estimate of 1–2 includes the Rust function, spec, independent oracle and generated fixtures;
use separate oracle and implementation rows where protected paths require it. A binding bundle **B**
is 5 more medium rows: C, wasm/JS, Go pure, Go cgo and Python ctypes, one per surface, including
error mapping, types, fixture replay and examples. PyO3 is absent (`dod.md` D5.11): budget **+1 medium
row per candidate** only after owner approval of that surface and its dependencies; initial scaffolding
is extra. Thus core 1–2 + B means 6–7 rows, or 7–8 with an established PyO3 surface.
These are planning estimates, not measured performance. Large research topics need decomposition first.

Source key **R** means original definitions in the named repository spec under the project's
MIT OR Apache-2.0 terms; no upstream code or dataset is required. **Q** means scipy 1.16.3 documentation
(names provisional via `dod.md`), BSD-3-Clause per `PROVENANCE.md`; independent reference values only.
**L** means the named paper/book in `PROVENANCE.md`, as published, not code; its text has not been
read and permission to reproduce text or tables is not established. No candidate licenses external
data by inference. Joe-Kuo terms remain unverified and require the owner's check before access/use.
All new code would be original, dependency-free, allocation-free and `no_std` under Q1/Q2.

`T: Float` is implied in every generic signature sketch. O is independent exact integers/rationals
(or mpmath at 50 digits); X is independent scipy/numpy/Python float computation; P is a property.
A Rust wrapper calling its scalar function is P only, never an O/X reference generator.

## Candidates

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence / data | Oracle routes | Size | Needs and owner |
|---|---|---|---|---|---|---|
| C1 Convenience | `lattice_points<T>(start: u64, n_points: u64, generator: &[u64], out: &mut [T]) -> Result<(), Error>` | Fill a caller's integration block without a scalar loop; frequent use implied by `spec/halton_points.yaml`, applied to `spec/lattice.yaml`. | R: those specs, Q6; no external data. | O integer modular residues; X numpy residues and truncation; P scalar equivalence and period N. | 1–2 + B | Existing oracle tooling only; no new lint/dependency/research; STAT-2. |
| C2 Convenience | `scrambled_halton_points<T>(start: u64, dim: usize, seed: u64, out: &mut [T]) -> Result<(), Error>` | Fill randomized integration blocks while keeping one scramble per block; frequent use, `spec/scrambled_halton.yaml` plus batch precedent. | R: those specs and Q5; affine rule, no external permutations/data. | O exact digit fractions; X independent full digit permutations; P scalar and split-batch equality. | 1–2 + B | Existing tooling only; retain affine naming and same seed across rows; STAT-2. |
| C3 Convenience | `owen_sobol_points<T>(start: u64, dim: usize, seed: u64, out: &mut [T]) -> Result<(), Error>` | Fill scrambled blocks for replicated integration without hand-written loops; frequent use, `spec/owen_sobol.yaml`, `spec/sobol_table.yaml`. | R: Q7/Q8 definitions; L: Owen (1995), Sobol (1967), unread; own directions only. | O integer Gray-code/bit-tree oracle; X numpy bit operations; P scalar equality and split batches. | 1–2 + B | No new tooling; basic scalar wrapper first, table acceleration separate; STAT-2. |
| C4 Convenience | `hammersley_points<T>(start: u64, n_points: u64, dim: usize, out: &mut [T]) -> Result<(), Error>` | Fill all or part of a fixed-size design using the total set size; frequent use, `spec/hammersley.yaml`, batch precedent. | R: Q4 and specs; L: Hammersley (1960), unread; no data. | O exact index/N and digit fractions; X independent float formula; P scalar equality and chunking with fixed N. | 1–2 + B | Existing tooling only; distinguish total N from batch length; STAT-2. |
| C5 Convenience | `scale_unit_points<T>(points: &mut [T], lower: &[T], upper: &[T]) -> Result<(), Error>` | Map a unit-cube design to integration bounds; provisional Q `scale`, recorded in `dod.md` D1.9. | R: unit-cube scope; Q, no data; function documentation still unverified. | O rational affine map; X Q scale after verification; P identity and monotonicity. | 2 + B | Decide rounding/overflow/endpoints: transformed values are not Q2 unit points; no libm needed; STAT-2 utility. |
| C6 Convenience | `unscale_points<T>(points: &mut [T], lower: &[T], upper: &[T]) -> Result<(), Error>` | Bring physical coordinates back to the discrepancy domain; frequent use, inverse of C5 and discrepancy input ranges. | R: discrepancy specs; Q scale inverse capability unverified; no data. | O exact represented-input ratios; X Python float mirror; P bounded round-trip error. | 2 + B | Define degenerate bounds, in-place validation and rounding before work; STAT-2 utility. |
| S1 Sibling | `sobol_joe_kuo_point<T>(n: u64, out: &mut [T]) -> Result<(), Error>` | Offer tuned high-dimensional directions; `PLAN.md` adjustment 2 says own numbers are not tuned. | Joe-Kuo data: NOT admitted/read; terms unverified, owner check required. Q Sobol values only after data/version alignment. | O independently derive recurrence using approved data; X Q Sobol unscrambled; P net properties. | Research, then 2 core + B | Original exclusion was unchecked data licence; still holds. Owner must approve data source, version, terms and table generation; STAT-2. |
| S2 Sibling | `generalized_halton_point<T>(n: u64, bases: &[u32], permutations: &[u32], out: &mut [T]) -> Result<(), Error>` | Accept user-specified digit permutations for reproducible designs; `PLAN.md` later generalized Halton topic. | R radical inverse; L Halton (1960), unread; caller data need their own source terms. | O exact digit sums; X independent Python permutation evaluation; P identity map and digit bijections. | Research, then 2 core + B | Original reason no source read still holds for literature variants. Define packed layout, zero tails and bijection validation; owner checks any shipped tables; STAT-2. |
| S3 Sibling | `fill_qmc_u64(start: u64, dim: usize, out: &mut [u64]) -> Result<(), Error>` | Adapt QMC indices to stream consumers; `PLAN.md` later random-number interface topic. | R Sobol integer spec; provisional Q QMCEngine documentation, BSD-3-Clause; no data. | O exact directions; X numpy XOR; P chunk/skip equivalence. | Research, then 2 core + B | No original exclusion reason stated; interface design still open. QMC is not IID; choose stateless adapter vs caller-owned cursor and overflow contract, no RNG dependency; STAT-2. |
| S4 Sibling | `star_discrepancy_nd<T>(points: &[T], dim: usize, work: &mut [T]) -> Result<T, Error>` | Evaluate sup-norm quality beyond 2D; `PLAN.md` later star topic and `spec/star_discrepancy.yaml` dimensional limit. | R 1D/2D grid definition; no external code/data; literature algorithm not yet admitted. | O exhaustive rational grid on tiny sets; X numpy brute force; P marginal lower bounds and permutation invariance. | Research, then at least 3 core + B | No original exclusion reason stated; exponential cost remains. Owner chooses dimension/point caps and scratch contract; split into medium rows; STAT-2. |
| S5 Sibling | `update_centered_discrepancy_squared<T>(points: &[T], dim: usize, point: &[T], current: T) -> Result<T, Error>` | Score a newly appended design point without quadratic recomputation; provisional Q `update_discrepancy`, `dod.md` D1.9. | R centered spec/Q9; Q BSD-3-Clause, semantics unverified; no data. | O rational recomputation; X Q only after confirming its iterative normalization; P agreement with full recomputation. | 2 + B | Not explicitly excluded by PLAN; define current-value normalization and cancellation bounds. New generator route, no new lint/dependency; STAT-2. |
| S6 Sibling | `minimum_separation_squared<T>(points: &[T], dim: usize) -> Result<T, Error>` | Assess point crowding alongside discrepancy; provisional Q `geometric_discrepancy`, `dod.md` D1.9. | R point-set scope; Q BSD-3-Clause, metric mapping unverified; no data. | O rational pair distances; X numpy brute-force pairs; P point permutation invariance and duplicate zero. | 2 + B | Not explicitly excluded by PLAN. Decide metric, singleton rule, complexity cap; squared form avoids sqrt; STAT-2 candidate subject to catalog boundary confirmation. |
| A1 Adjacent | `latin_hypercube_points<T>(seed: u64, dim: usize, out: &mut [T]) -> Result<(), Error>` | Provide stratified designs when a digital net is unsuitable; PLAN later list, provisional Q LatinHypercube. | Q BSD-3-Clause; no approved shuffle/jitter definition yet; no data. | O integer strata; X Q distribution/properties, not seed equality; P one sample per stratum. | Research, then 2 core + B in owner crate | PLAN explicitly assigns ricemath-sampling, STAT-3; exclusion still holds. No cross-crate dependency added here; define randomness there. |
| A2 Adjacent | `normal_qmc_points<T>(unit: &[T], mean: &[T], factor: &[T], out: &mut [T]) -> Result<(), Error>` | Transform unit points to correlated Gaussian inputs; provisional Q MultivariateNormalQMC, `dod.md` input limits. | Q BSD-3-Clause; inverse-CDF source not admitted; no data. | O mpmath quantiles at 50 digits; X Q after confirming factor convention; P identity factor and symmetry. | Research, then at least 3 core + B in owner crate | Catalog owner: distribution/normal-transform crate, row id unavailable here, owner must identify it; not STAT-2. Needs inverse CDF, endpoint policy and transcendental support approved there. |
| A3 Adjacent | `multinomial_qmc_counts<T>(unit: &[T], trials: u64, probabilities: &[T], out: &mut [u64]) -> Result<(), Error>` | Turn low-discrepancy inputs into category counts; provisional Q MultinomialQMC, `dod.md` input limits. | Q BSD-3-Clause; count-transform source/algorithm not admitted; no data. | O exact small-trial probabilities; X Q statistical checks, not seed equality; P count conservation and zero-probability bins. | Research, then at least 3 core + B in owner crate | Proposed owner ricemath-sampling, STAT-3, confirm count-distribution boundary; no STAT-2 dependency. Choose mapping and prove distribution before coding. |

## Implementation handoff

Drafts use the existing spec field set with `status: proposed`; they are outside `spec/` and are
not claims that functions or fixtures exist. Fixtures must be generated in a separately authorized
oracle row, never hand-entered or produced by the Rust function under test. New rows need explicit
module/export scaffolding authorization where Q11 and the per-row protected paths require it.
Keep all existing fixtures intact. Every new test must finish in under one minute, with small
fixed property domains and no benchmark added to the gate. No Petri or external state change is proposed.

For each batch draft, reserve two medium core rows when new fixture infrastructure is needed:
first oracle/fixture generation, then Rust/spec/tests. Afterward schedule B surface rows and decide
PyO3 separately. Prove the following shared Given/When/Then cases in the test file each draft names:

- Given generated scalar reference rows, when a batch is filled, then every coordinate matches O/X under the scalar spec's tolerance (`generated_routes`).
- Given valid inputs including zero rows and the last representable index, when filling a batch, then scalar equality, split-batch equality and untouched surrounding sentinels hold (`batch_properties`).
- Given malformed dimensions/shapes and overflowing end indices, when filling a batch, then the specified first error is returned and the entire output is unchanged (`batch_errors`).

## Ranked decisions before work starts

1. **C1 lattice_points** — draft `proposed/lattice_points.yaml`; approve oracle/module row scopes and B schedule; all math already defined.
2. **C2 scrambled_halton_points** — draft `proposed/scrambled_halton_points.yaml`; approve batch naming that explicitly retains affine scrambling and B schedule.
3. **C3 owen_sobol_points** — draft `proposed/owen_sobol_points.yaml`; approve simple scalar composition first; defer table acceleration and decide B schedule.
4. **C4 hammersley_points** — draft `proposed/hammersley_points.yaml`; approve empty-batch endpoint semantics and total-N parameter order, then B schedule.
5. **S5 update_centered_discrepancy_squared** — verify pinned upstream normalization or adopt an explicitly different current-value contract; approve error bounds and oracle scope.
6. **C5 scale_unit_points** — decide transformed-output rounding and overflow policy, then verify pinned documentation.
7. **C6 unscale_points** — settle C5 first, reject zero-width bounds and define round-trip tolerance.
8. **S6 minimum_separation_squared** — confirm STAT-2 ownership, metric and singleton contract; verify upstream comparison semantics.
9. **S1 sobol_joe_kuo_point** — owner must approve direction-data licence/version before any access; no data is authorized now.
10. **S2 generalized_halton_point** — choose explicit caller permutations vs a named literature family, then source admission and any data terms.
11. **S3 fill_qmc_u64** — decide stream ownership, overflow and non-IID documentation before selecting an adapter shape.
12. **A1 latin_hypercube_points** — route to STAT-3 and choose the exact shuffle/jitter algorithm there.
13. **S4 star_discrepancy_nd** — approve hard size caps and medium-row decomposition of the exhaustive algorithm or admit another source.
14. **A3 multinomial_qmc_counts** — confirm STAT-3 ownership and transform definition; admit a reference before implementation.
15. **A2 normal_qmc_points** — identify the catalog owner and approve inverse-CDF/source requirements there; no dependency added to STAT-2.
