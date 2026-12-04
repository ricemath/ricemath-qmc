# Go package qmc

## Status

The pure Go package ports the 43 public functions checked by
`TestEveryRustFunctionHasAGoFunction`. It is not published.

| Go part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8: document and checked examples | Done |
| 9: cgo package | Done |

## Use

The module path is `github.com/ricemath/ricemath-qmc-rust/go`; the package name
is `qmc`. Use Go 1.24 or newer. The package uses the standard library only,
with no third-party modules and no cgo requirement.

Until publication, use a clone and add a local `replace` line to your own
`go.mod` (adjust the relative path to your clone):

```go.mod
require github.com/ricemath/ricemath-qmc-rust/go v0.0.0

replace github.com/ricemath/ricemath-qmc-rust/go => ../ricemath-qmc-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-qmc-rust/go"
```

## API

Generic float functions accept `float32` and `float64`, including named types,
through the type set `Float` (`~float32 | ~float64`). Choose the type with a typed
slice or an explicit argument such as `qmc.VanDerCorput[float32](n)`.
Fallible functions return `error` alongside a value, or just `error` when writing
an output slice. Check errors before using a result.

All quantities are dimensionless. Coordinates are in `[0, 1)`; discrepancies
accept input coordinates in `[0, 1]`. Fixed-point `uint64` values represent
fractions with units of `2^-64`. Indices, dimensions, bases, seeds, counts and
generators are integers. Weights and discrepancy values are dimensionless.
Every function ending in `Squared` returns the square, while `StarDiscrepancy1d`
and `StarDiscrepancy2d` return the discrepancy itself. `CbcGenerator` and
`LatticeCriterion` return the criterion e2. Point arrays are row-major:
point i occupies `points[i*dim:(i+1)*dim]`.

| Rust function | Go function |
|---|---|
| `weighted_l2_star_discrepancy_squared` | `WeightedL2StarDiscrepancySquared` |
| `weighted_centered_discrepancy_squared` | `WeightedCenteredDiscrepancySquared` |
| `symmetric_discrepancy_squared` | `SymmetricDiscrepancySquared` |
| `unanchored_discrepancy_squared` | `UnanchoredDiscrepancySquared` |
| `l2_star_discrepancy_squared` | `L2StarDiscrepancySquared` |
| `centered_discrepancy_squared` | `CenteredDiscrepancySquared` |
| `star_discrepancy_1d` | `StarDiscrepancy1d` |
| `star_discrepancy_2d` | `StarDiscrepancy2d` |
| `wrap_around_discrepancy_squared` | `WrapAroundDiscrepancySquared` |
| `mixture_discrepancy_squared` | `MixtureDiscrepancySquared` |
| `nth_prime` | `NthPrime` |
| `halton_point` | `HaltonPoint` |
| `mix64` | `Mix64` |
| `dimension_seed` | `DimensionSeed` |
| `lattice_point` | `LatticePoint` |
| `korobov_generator` | `KorobovGenerator` |
| `shifted_lattice_point` | `ShiftedLatticePoint` |
| `cbc_generator` | `CbcGenerator` |
| `lattice_criterion` | `LatticeCriterion` |
| `embedded_lattice_point` | `EmbeddedLatticePoint` |
| `embedded_lattice_point_u64` | `EmbeddedLatticePointU64` |
| `owen_scramble_u64` | `OwenScrambleU64` |
| `owen_van_der_corput` | `OwenVanDerCorput` |
| `owen_sobol_point` | `OwenSobolPoint` |
| `digital_shift_sobol_point` | `DigitalShiftSobolPoint` |
| `lms_sobol_point_u64` | `LmsSobolPointU64` |
| `lms_sobol_point` | `LmsSobolPoint` |
| `scrambled_radical_inverse` | `ScrambledRadicalInverse` |
| `scrambled_halton_point` | `ScrambledHaltonPoint` |
| `leaped_halton_point` | `LeapedHaltonPoint` |
| `permuted_radical_inverse` | `PermutedRadicalInverse` |
| `permuted_halton_point` | `PermutedHaltonPoint` |
| `radical_inverse_exact` | `RadicalInverseExact` |
| `radical_inverse` | `RadicalInverse` |
| `van_der_corput` | `VanDerCorput` |
| `unit_from_u64` | `UnitFromU64` |
| `sobol_point_u64` | `SobolPointU64` |
| `sobol_point` | `SobolPoint` |
| `interlaced_sobol_point_u64` | `InterlacedSobolPointU64` |
| `interlaced_sobol_point` | `InterlacedSobolPoint` |
| `sobol_point_u64_with` | `SobolPointU64With` |
| `sobol_point_with` | `SobolPointWith` |
| `sobol_points_with` | `SobolPointsWith` |

| Rust type or variant | Go name and representation |
|---|---|
| `Float` | `Float`: generic type set for floats |
| `sobol_table::SobolTable<D>` | `SobolTable[T]`: cached directions; construct with `NewSobolTable[T](dim)` |
| `Error` | `error`: interface carrying one of the two pointer types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, sentinel `ErrInvalidInput` |
| `Error::LengthMismatch { name, expected, got }` | `*LengthMismatchError { Name, Expected, Got }`, sentinel `ErrLengthMismatch` |
| `f32`, `f64` | `float32`, `float64` |
| `u128` in exact fractions | `*big.Int`: independently owned numerator and denominator from `RadicalInverseExact` |

`MaxDimension` is 1000; `Version` identifies the Rust crate version ported.
`NewSobolTable` allocates storage for its active dimension; tables are immutable
and may be shared. Table point functions may select a nonempty coordinate prefix;
`SobolPointsWith` uses all active coordinates and accepts a zero-count batch.
Construct a table before use; its zero value is not active.

Sobol uses this crate's own direction numbers in natural index order. These are
not Joe–Kuo numbers; quality in high dimensions is not tuned. Affine Halton
scrambling and the full digit permutations have separate functions. The former
supports the first 1000 primes; the latter supports the first 54 primes.
See the function comments in [go/](../go/) for input bounds, work slices, check
order and formulas. Callers supply output and work slices; some Go functions
also allocate internally, including exact integers and Sobol table construction.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrLengthMismatch`. Use `errors.Is`
to check the category, including through a wrapped error. Use `errors.As` with
`var detail *qmc.InvalidInputError` or `var detail *qmc.LengthMismatchError`
and pass `&detail` to read structured fields. Names preserve the Rust input
names, such as `base` and `n_points`.

The concrete types retain the Rust `Display` texts (placeholders denote fields):

```text
invalid input {name}: {reason}
length of {name} is {got}, it must be {expected}
```

`InvalidInputError` carries `Name` and `Reason`; `LengthMismatchError` carries
`Name`, `Expected` and `Got`. Neither sentinel carries per-call details. The
example below shows both category checking and structured detail access.

## Results and bits

Go functions follow the steps of the Rust code. Do not assume every Go result
is bit-identical to Rust: arithmetic results can differ in their last bits.
The Go tests keep tested results within each fixture row's tolerance, using the
same bounds as the Rust tests. Point fixtures with zero ULP tolerance require
bit-for-bit agreement: exact fractions are truncated downward into the chosen
float type, and stay below 1 even at the largest index.

Go's `math` transcendental functions are not the libm algorithms; float32 calls
through that API would compute in float64 and convert back. This package
currently needs no transcendental functions. Its math wrappers such as absolute
value use float64 and convert back; ordinary float32 arithmetic runs in float32.
Products that feed a sum are written `T(x*y) + z`: the explicit conversion
rounds the product so no architecture fuses it into an FMA.

## Tests

The fixture replays use `tests/fixtures/points.tsv`, `points_f32.tsv`,
`integers.tsv`, `discrepancy.tsv`, `discrepancy_f32.tsv`, with `cases.tsv` for
vectors and `sets.tsv` for represented coordinates. Additional tables in
`tests/data/` are `weighted_discrepancy`, `symmetric_unanchored`, `star`, `cbc`,
`embedded_lattice`, `lattice_criterion`, `permuted_halton`, `lms_sobol` and
`interlaced`, each with `.tsv` and `_f32.tsv` forms. Replay tests report any
skipped point-set families; the weighted and star replays currently skip the
Halton/Sobol families they do not construct. Separate point replays test those
functions. Properties supplement reference values and error cases.

Run the repository gate from the clone root:

```sh
nice -n 10 tools/gate.sh
```

Its Go steps use the following commands (Go commands run in `go/`); formatters
must list no files. The gate also checks no `go.sum` or `require` in this module.
Tools are separate executables and add no library dependencies.

```sh
# From the clone root:
gofumpt -l go
goimports -l go

# From go/:
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./... # reads go/.golangci.yml from this directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate sets `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`. It reports
missing optional tools as skipped. Without a C compiler it runs tests without
the race detector. Cross builds include big-endian linux/s390x; these build
the package and do not execute target tests.

For just the five examples and two document checks, run from the clone root:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

These bodies are copied from the marked portions of `go/example_test.go`.
They use the imports `qmc`, `fmt` and `errors` shown by the complete example
file. Float output uses ten significant digits; fixed-point integers elsewhere
in the examples print all digits to preserve their meaning.

The first weighted fixture row in `tests/data/weighted_discrepancy.tsv` uses a
one-point, one-dimensional Halton set starting at index zero, with weight 1:

```go
points := make([]float64, 1)
if err := qmc.HaltonPoint(0, points); err != nil {
	panic(err)
}
squared, err := qmc.WeightedL2StarDiscrepancySquared(points, 1, []float64{1})
if err != nil {
	panic(err)
}
fmt.Printf("weighted L2-star squared: %.10g\n", squared)
```

The first error row in `points.tsv` calls radical inverse with index 5 and
base 0 (`invalid:base`):

```go
_, err := qmc.RadicalInverse[float64](5, 0)
fmt.Printf("invalid input: %t\n", errors.Is(err, qmc.ErrInvalidInput))
var detail *qmc.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("%s: %s\n", detail.Name, detail.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
weighted L2-star squared: 0.3333333333
invalid input: true
base: must be at least 2
```

The remaining checked examples use the first `lattice_point` row in
`points.tsv` (the fib89 vector in `cases.tsv`), the first
`owen_scramble_u64` row in `integers.tsv`, and the first
`wrap_around_discrepancy_squared` row in `discrepancy.tsv`. The latter reads
`h16_d2` from `sets.tsv` so its input preserves the fixture quantization.


## cgo package

Import `github.com/ricemath/ricemath-qmc-rust/go/cgo` as `qmccgo` to call the
Rust implementation through the C library. First build its static library from
the repository root:

```sh
cargo build --release -p ricemath-qmc-capi
```

This optional package needs cgo, a C compiler, and the static library at
`target/release/libricemath_qmc_capi.a`. Float64 functions use the pure Go
names with concrete float64 arguments; float32 functions add `F32`.
`SobolTable[T]` owns C directions, with capacity 64, and must be constructed
with `NewSobolTable[T]`. Errors support `errors.Is` and `errors.As` with the
pure Go package's error types. Calls carry separate error records and can run
concurrently; initialized tables can be shared.

The header also exposes Hammersley points and Halton batches, which have no
pure Go port yet. Their agreement replays are deferred to their porting row.
The package comment lists the functions available only in pure Go.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`, on
Intel Xeon E5-2650 v4 @ 2.20GHz:

| Benchmark | ns/op |
|---|---:|
| WeightedL2StarDiscrepancySquaredGo | 2459 |
| WeightedL2StarDiscrepancySquaredCgo | 41070 |
| SobolPointU64Go | 1188 |
| SobolPointU64Cgo | 21146 |

The weighted benchmark uses the first valid row in
`tests/data/weighted_discrepancy.tsv`; the fixed-point Sobol benchmark uses
`tests/fixtures/integers.tsv`. Neither function has a row in `points.tsv`.
These single-iteration measurements include cold-call overhead and do not
estimate sustained throughput. Choose pure Go by default for simpler builds
and these small calls. Choose cgo when the Rust implementation's exact
floating-point results are required. Both precisions matched all 23,622
replayed coordinate rows bit for bit, with 44 matching error rows; the
fixtures do not establish bit identity for every possible arithmetic input.
With `CGO_ENABLED=0`, only the package documentation builds.
