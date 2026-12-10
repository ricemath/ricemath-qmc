// Package qmccgo calls Rust through the C ABI, covering float64, F32-suffixed float32, integer, exact-fraction, and SobolTable APIs.
// Pure Go qmc is the default. This package requires cgo, a C compiler, and target/release/libricemath_qmc_capi.a:
// build it first with cargo build --release -p ricemath-qmc-capi. C tables have capacity 64; errors use qmc's types.
// Only pure Go provides EmbeddedLatticePointU64, DigitalShiftSobolPoint, LmsSobolPointU64, LmsSobolPoint,
// PermutedRadicalInverse, PermutedHaltonPoint, InterlacedSobolPointU64, and InterlacedSobolPoint.
//
// This package is for tests in a clone of this repository. Build the C library first
// (cargo build --release -p ricemath-qmc-capi, as tools/gate.sh does).
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
package qmccgo
