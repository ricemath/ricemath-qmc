# qmc

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qmc.svg)](https://pkg.go.dev/ricemath.com/qmc)

This package calculates Quasi-Monte Carlo point sets (Halton, Sobol, lattice and Owen-scrambled) and squared discrepancies. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/qmc@latest
```

Use Go 1.24 or later. The package has no cgo and needs no other module.

## Example

```go
package main

import (
	"fmt"

	qmc "ricemath.com/qmc"
)

func main() {
	points := make([]float64, 1)
	if err := qmc.HaltonPoint(0, points); err != nil {
		panic(err)
	}
	squared, err := qmc.WeightedL2StarDiscrepancySquared(points, 1, []float64{1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("weighted L2-star squared: %.10g\n", squared)
}
```

Output:

```text
weighted L2-star squared: 0.3333333333
```

## Functions

| Function or type | Use |
|---|---|
| `Float` | Type set `~float32 \| ~float64` for generic functions |
| `SobolTable[T]`, `NewSobolTable` | Cached Sobol directions |
| `WeightedL2StarDiscrepancySquared`, `L2StarDiscrepancySquared` | L2-star discrepancy squared |
| `WeightedCenteredDiscrepancySquared`, `CenteredDiscrepancySquared` | Centered discrepancy squared |
| `SymmetricDiscrepancySquared`, `UnanchoredDiscrepancySquared` | Symmetric and unanchored discrepancy squared |
| `WrapAroundDiscrepancySquared`, `MixtureDiscrepancySquared` | Wrap-around and mixture discrepancy squared |
| `StarDiscrepancy1d`, `StarDiscrepancy2d` | Star discrepancy |
| `NthPrime`, `HaltonPoint` | Primes and Halton points |
| `ScrambledHaltonPoint`, `LeapedHaltonPoint`, `PermutedHaltonPoint` | Halton variants |
| `RadicalInverse`, `RadicalInverseExact`, `VanDerCorput` | Radical inverses |
| `ScrambledRadicalInverse`, `PermutedRadicalInverse` | Scrambled radical inverses |
| `Mix64`, `DimensionSeed`, `UnitFromU64` | Hash and conversion helpers |
| `LatticePoint`, `ShiftedLatticePoint`, `EmbeddedLatticePoint`, `EmbeddedLatticePointU64` | Lattice points |
| `KorobovGenerator`, `CbcGenerator`, `LatticeCriterion` | Lattice generators and criterion |
| `SobolPoint`, `SobolPointU64`, `InterlacedSobolPoint`, `InterlacedSobolPointU64` | Sobol points |
| `SobolPointWith`, `SobolPointU64With`, `SobolPointsWith` | Sobol points from a table |
| `OwenScrambleU64`, `OwenVanDerCorput`, `OwenSobolPoint` | Owen scrambling |
| `DigitalShiftSobolPoint`, `LmsSobolPoint`, `LmsSobolPointU64` | Shifted and matrix-scrambled Sobol points |

## Errors

A function that can fail returns an `error`. The two sentinels are `ErrInvalidInput` and `ErrLengthMismatch`. Use `errors.Is` to test the category. Use `errors.As` with `*InvalidInputError` or `*LengthMismatchError` to read the fields.

## Accuracy

Go functions follow the steps of the Rust code. Not every result is bit-identical to Rust: arithmetic results can differ in the last bits. The tests keep results within the tolerance of each fixture row. Point fixtures with zero ULP tolerance agree bit for bit.

## Versions

A release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/qmc
- https://github.com/ricemath/ricemath-qmc/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
