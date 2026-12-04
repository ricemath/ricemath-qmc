// Package qmccgo calls the Rust library through its C ABI. The pure Go package
// qmc is the default; this optional package needs cgo, a C compiler, and
// target/release/libricemath_qmc_capi.a built with cargo build --release -p ricemath-qmc-capi.
// It covers float64 functions, float32 functions with suffix F32, exact fractions,
// integer helpers, and caller-owned SobolTable directions (capacity 64).
// Float wrappers use concrete types; NewSobolTable and SobolPointU64With retain
// a generic float parameter for table compatibility. Errors use qmc's types.
// Pure Go alone provides EmbeddedLatticePointU64, DigitalShiftSobolPoint,
// LmsSobolPointU64, LmsSobolPoint, PermutedRadicalInverse, PermutedHaltonPoint,
// InterlacedSobolPointU64, and InterlacedSobolPoint.
package qmccgo
