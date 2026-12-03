package qmc

import (
	"math/bits"
	"slices"
)

// ScrambledRadicalInverse returns sum_i ((a_i*d_i+c_i) mod base)/base^(i+1),
// truncated to T. All J digits are permuted, where base^J >= 2^64 first holds;
// h_i = Mix64(seed ^ Mix64(i)), a_i = 1+h_i mod (base-1), c_i = (h_i>>32) mod base.
// The dimensionless result is in [0, 1), including for index zero.
// Errors: *InvalidInputError named "base" unless base is among the first 1000 primes.
func ScrambledRadicalInverse[T Float](n uint64, base uint32, seed uint64) (T, error) {
	if !slices.Contains(haltonPrimes[:], base) {
		return 0, &InvalidInputError{Name: "base", Reason: "must be one of the first 1000 primes"}
	}
	b := uint64(base)
	num, den := u128{}, u128{0, 1}
	for i := uint64(0); den.hi == 0; i++ {
		d := n % b
		n /= b
		h := Mix64(seed ^ Mix64(i))
		a, c := 1+h%(b-1), (h>>32)%b
		digit := (a*d + c) % b
		num = radicalMul(num, b).add(u128{0, digit})
		den = radicalMul(den, b)
	}
	return truncateRatio[T](num, den), nil
}

// ScrambledHaltonPoint writes the dimensionless coordinates in [0, 1) of n:
// out[j] = ScrambledRadicalInverse(n, p_j, DimensionSeed(seed, j)).
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// An error leaves out unchanged.
func ScrambledHaltonPoint[T Float](n uint64, seed uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		value, err := ScrambledRadicalInverse[T](n, haltonPrimes[j], DimensionSeed(seed, j))
		if err != nil {
			return err
		}
		out[j] = value
	}
	return nil
}

// radicalInverseWide returns the full product's radical inverse, provided its
// denominator is at most base*2^64. Multiplication is bounded before it occurs.
func radicalInverseWide(index u128, base uint32) (u128, u128, bool) {
	b := uint64(base)
	num, den := u128{}, u128{0, 1}
	limit := u128{b, 0}
	for index != (u128{}) {
		qhi, rem := index.hi/b, index.hi%b
		qlo, digit := bits.Div64(rem, index.lo, b)
		index = u128{qhi, qlo}
		if (u128{1, 0}).less(den) {
			return u128{}, u128{}, false
		}
		den = radicalMul(den, b)
		if limit.less(den) {
			return u128{}, u128{}, false
		}
		num = radicalMul(num, b).add(u128{0, digit})
	}
	return num, den, true
}

// LeapedHaltonPoint writes the Halton point of the exact product n*leap,
// truncated to T, with dimensionless coordinates in [0, 1).
// Errors: *InvalidInputError checked in order: "out" for dimension outside
// 1..1000, "leap" for zero, then "n" if a denominator exceeds base*2^64.
// An error leaves out unchanged, including when the product exceeds uint64.
func LeapedHaltonPoint[T Float](n uint64, leap uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	if leap == 0 {
		return &InvalidInputError{Name: "leap", Reason: "must be at least 1"}
	}
	hi, lo := bits.Mul64(n, leap)
	if hi == 0 {
		return HaltonPoint(lo, out)
	}
	index := u128{hi, lo}
	for j := range out {
		if _, _, ok := radicalInverseWide(index, haltonPrimes[j]); !ok {
			return &InvalidInputError{Name: "n", Reason: "n * leap is too large"}
		}
	}
	for j := range out {
		num, den, _ := radicalInverseWide(index, haltonPrimes[j])
		out[j] = truncateRatio[T](num, den)
	}
	return nil
}

func digitPermutation(base uint32, seed, position uint64) [256]uint8 {
	var table [256]uint8
	for j := range table {
		table[j] = uint8(j)
	}
	s := Mix64(seed ^ Mix64(position))
	for t := uint64(base) - 1; t > 0; t-- {
		r, _ := bits.Mul64(Mix64(s^t), t+1)
		table[t], table[r] = table[r], table[t]
	}
	return table
}

// PermutedRadicalInverse returns sum_i pi_i(d_i)/base^(i+1), truncated to T.
// For each of J positions (base^J >= 2^64), pi starts as the identity and
// swaps t down to 1 with floor(Mix64(Mix64(seed ^ Mix64(i)) ^ t)*(t+1)/2^64).
// Leading zeros are permuted. The dimensionless result is in [0, 1).
// Errors: *InvalidInputError named "base" unless base is among the first 54 primes.
func PermutedRadicalInverse[T Float](n uint64, base uint32, seed uint64) (T, error) {
	if !slices.Contains(haltonPrimes[:54], base) {
		return 0, &InvalidInputError{Name: "base", Reason: "must be one of the first 54 primes"}
	}
	b := uint64(base)
	num, den := u128{}, u128{0, 1}
	for position := uint64(0); den.hi == 0; position++ {
		table := digitPermutation(base, seed, position)
		digit := table[n%b]
		n /= b
		num = radicalMul(num, b).add(u128{0, uint64(digit)})
		den = radicalMul(den, b)
	}
	return truncateRatio[T](num, den), nil
}

// PermutedHaltonPoint writes out[j] = PermutedRadicalInverse(n, p_j,
// DimensionSeed(seed, j)), dimensionless in [0, 1), truncated to T.
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 54.
// An error leaves out unchanged.
func PermutedHaltonPoint[T Float](n uint64, seed uint64, out []T) error {
	if err := checkOutLen(len(out), 54); err != nil {
		return err
	}
	for j := range out {
		value, err := PermutedRadicalInverse[T](n, haltonPrimes[j], DimensionSeed(seed, j))
		if err != nil {
			return err
		}
		out[j] = value
	}
	return nil
}
