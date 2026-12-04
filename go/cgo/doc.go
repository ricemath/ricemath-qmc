// Package qmccgo calls Rust through the C ABI, covering float64, F32-suffixed float32, integer, exact-fraction, and SobolTable APIs.
// Pure Go qmc is the default. This package requires cgo, a C compiler, and target/release/libricemath_qmc_capi.a:
// build it first with cargo build --release -p ricemath-qmc-capi. C tables have capacity 64; errors use qmc's types.
// Only pure Go provides EmbeddedLatticePointU64, DigitalShiftSobolPoint, LmsSobolPointU64, LmsSobolPoint,
// PermutedRadicalInverse, PermutedHaltonPoint, InterlacedSobolPointU64, and InterlacedSobolPoint.
package qmccgo
