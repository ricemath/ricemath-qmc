// Package qmc provides Quasi-Monte Carlo point sets and squared discrepancies.
//
// It ports this repository's Rust crate ricemath-qmc for float32 and float64.
// Coordinates are dimensionless values in [0, 1). Point functions truncate
// exact fractions and write into caller slices whose lengths specify the
// dimension. The package is pure Go and uses the standard library only.
//
// # What it calculates
//
// The package has Halton, Sobol, lattice and Owen-scrambled point functions,
// radical inverses, and weighted and unweighted squared discrepancies.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Generic functions accept both.
// [SobolTable] holds cached Sobol directions; make one with [NewSobolTable].
// [MaxDimension] is the largest dimension. [Version] is the version of the
// Rust crate that this package ports.
//
// # Errors
//
// A function that can fail returns an error. The two sentinels are
// [ErrInvalidInput] and [ErrLengthMismatch]. Use errors.Is to test the
// category. Use errors.As with [InvalidInputError] or [LengthMismatchError]
// to read the fields.
//
// # Examples
//
// See the examples in example_test.go. They show on pkg.go.dev with the
// function that they use.
package qmc
