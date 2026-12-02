// Package qmc provides Quasi-Monte Carlo point sets and squared discrepancies.
// It ports this repository's Rust crate ricemath-qmc for float32 and float64.
// Coordinates are dimensionless values in [0, 1); point functions truncate exact
// fractions and write into caller slices whose lengths specify the dimension.
package qmc

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.0"

// Float is the set of supported floating-point types, including named types.
type Float interface{ ~float32 | ~float64 }
