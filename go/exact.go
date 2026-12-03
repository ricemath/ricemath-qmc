package qmc

// The exact integer core: the conversion of an exact fraction to a float by
// truncation (design point Q2). Every point function computes a coordinate as a
// fraction num/den with 0 <= num < den <= 2^128 and converts it with
// truncateRatio, so a coordinate is never rounded up to 1.

import "math/bits"

// u128 is an unsigned 128-bit integer.
type u128 struct{ hi, lo uint64 }

// less reports whether x < y.
func (x u128) less(y u128) bool { return x.hi < y.hi || (x.hi == y.hi && x.lo < y.lo) }

// add returns x + y modulo 2^128.
func (x u128) add(y u128) u128 {
	lo, carry := bits.Add64(x.lo, y.lo, 0)
	hi, _ := bits.Add64(x.hi, y.hi, carry)
	return u128{hi, lo}
}

// sub returns x - y modulo 2^128.
func (x u128) sub(y u128) u128 {
	lo, borrow := bits.Sub64(x.lo, y.lo, 0)
	hi, _ := bits.Sub64(x.hi, y.hi, borrow)
	return u128{hi, lo}
}

// mantissaDigits is the number of significand bits of T.
func mantissaDigits[T Float]() uint {
	if is32[T]() {
		return 24
	}
	return 53
}

// leastPosition is the binary position of the smallest positive value of T.
func leastPosition[T Float]() uint {
	if is32[T]() {
		return 149
	}
	return 1074
}

// truncateRatio returns the largest value of T that is not above num/den.
// It needs num < den (den > 0).
//
// Method: the binary digits of the fraction by long division, one digit for each
// step, with rem < den all the time (rem+rem is formed only when it is below
// den), until mantissaDigits digits after the first 1, or the position of the
// smallest positive value of T, or a remainder of 0. The digits are an integer
// q < 2^mantissaDigits, and the result is q * 2^-position (exact).
func truncateRatio[T Float](num, den u128) T {
	if num == (u128{}) {
		return 0
	}
	rem := num
	var q uint64
	var digits, position uint
	for {
		position++
		gap := den.sub(rem)
		one := !rem.less(gap)
		if one {
			rem = rem.sub(gap)
		} else {
			rem = rem.add(rem)
		}
		if digits > 0 || one {
			q <<= 1
			if one {
				q |= 1
			}
			digits++
		}
		if digits == mantissaDigits[T]() || position == leastPosition[T]() || rem == (u128{}) {
			break
		}
	}
	return timesPow2Neg(fromU64[T](q), position)
}

// unitFromFixed returns the fraction x / 2^64 truncated to T.
func unitFromFixed[T Float](x uint64) T {
	return truncateRatio[T](u128{0, x}, u128{1, 0})
}
