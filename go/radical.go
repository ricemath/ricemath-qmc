package qmc

import (
	"math/big"
	"math/bits"
)

// RadicalInverseExact returns the unreduced, dimensionless fraction num/den =
// sum_i d_i/base^(i+1), where n = sum_i d_i*base^i and den = base^k for k
// digits. Index zero returns 0/1. The returned integers are independently owned.
//
// Errors: *InvalidInputError named "base" when base < 2.
func RadicalInverseExact(n uint64, base uint32) (num, den *big.Int, err error) {
	err = checkRadicalBase(base)
	if err != nil {
		return nil, nil, err
	}
	a, b := digitsReversed(n, base)
	return radicalBigInt(a), radicalBigInt(b), nil
}

func radicalBigInt(x u128) *big.Int {
	hi := new(big.Int).SetUint64(x.hi)
	return hi.Lsh(hi, 64).Or(hi, new(big.Int).SetUint64(x.lo))
}

func checkRadicalBase(base uint32) error {
	if base < 2 {
		return &InvalidInputError{Name: "base", Reason: "must be at least 2"}
	}
	return nil
}

// digitsReversed needs base >= 2. Both results are below base*2^64.
func digitsReversed(n uint64, base uint32) (num, den u128) {
	num, den = u128{}, u128{0, 1}
	b := uint64(base)
	for n > 0 {
		digit := n % b
		n /= b
		num = radicalMul(num, b).add(u128{0, digit})
		den = radicalMul(den, b)
	}
	return num, den
}

// radicalMul multiplies values whose product is known to fit in 128 bits.
func radicalMul(x u128, b uint64) u128 {
	hi, lo := bits.Mul64(x.lo, b)
	return u128{hi + x.hi*b, lo}
}

// RadicalInverse returns sum_i d_i/base^(i+1) truncated to T, where d_i
// are the base digits of n. The dimensionless result is in [0, 1).
//
// Errors: *InvalidInputError named "base" when base < 2.
func RadicalInverse[T Float](n uint64, base uint32) (T, error) {
	if err := checkRadicalBase(base); err != nil {
		return 0, err
	}
	num, den := digitsReversed(n, base)
	return truncateRatio[T](num, den), nil
}

// VanDerCorput returns reverse_bits(n)/2^64 truncated to T, the base-2
// radical inverse. The dimensionless result is in [0, 1), even at uint64 max.
//
// Errors: none.
func VanDerCorput[T Float](n uint64) T { return unitFromFixed[T](bits.Reverse64(n)) }

// UnitFromU64 returns the dimensionless fixed-point fraction x/2^64 truncated
// to T. The input has units of 2^-64; the result is in [0, 1).
//
// Errors: none.
func UnitFromU64[T Float](x uint64) T { return unitFromFixed[T](x) }
