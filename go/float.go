package qmc

// Float helpers shared by the functions of the package.
//
// Wrappers that give the libm bits (exact, or correctly rounded to nearest
// even, also for float32): abs, isNaN, isFinite, fromU64, fromF64, toF64 and
// timesPow2Neg (multiplications by exact powers of two, as in the Rust trait).
// Every one of them is computed in float64 and converted back to T, or is a
// plain conversion; none is another algorithm than libm. The package needs no
// transcendental function. Arithmetic on a float32 value is done in float32, so
// results agree with the Rust crate within the fixture tolerances.

import "math"

// is32 reports whether T has 24 significand bits (float32 or a named type of it).
func is32[T Float]() bool {
	pi := math.Pi
	return T(pi) == T(float32(pi))
}

// epsilon returns the distance from 1 to the next larger value of T.
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

// fromF64 returns the value of T nearest to v.
func fromF64[T Float](v float64) T { return T(v) }

// fromU64 returns the value of T nearest to v.
func fromU64[T Float](v uint64) T { return T(v) }

// toF64 returns x as float64 (exact).
func toF64[T Float](x T) float64 { return float64(x) }

// abs returns the absolute value of x.
func abs[T Float](x T) T { return T(math.Abs(float64(x))) }

// isNaN reports whether x is NaN.
func isNaN[T Float](x T) bool { return math.IsNaN(float64(x)) }

// isFinite reports whether x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsNaN(f) && !math.IsInf(f, 0)
}

// timesPow2Neg returns x * 2^-k by multiplications with exact powers of two.
func timesPow2Neg[T Float](x T, k uint) T {
	step := fromF64[T](0x1p-60)
	for ; k > 60; k -= 60 {
		x *= step
	}
	return x * fromF64[T](math.Ldexp(1, -int(k)))
}

// checkOutLen checks the length of an output slice: 1 to maxLen coordinates.
func checkOutLen(length, maxLen int) error {
	if length == 0 || length > maxLen {
		return &InvalidInputError{Name: "out", Reason: "the length (the dimension) must be 1 to the maximum dimension"}
	}
	return nil
}
