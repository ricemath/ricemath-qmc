package qmc

import "math/bits"

// OwenScrambleU64 scrambles x as a fixed-point fraction x/2^64. For bit j
// from the top, flip = Mix64(seed ^ Mix64(prefix | (1 << j))) >> 63,
// where prefix is the j leading bits of the original input. The returned
// integer represents a dimensionless fraction in the same units of 2^-64.
// This is a bijection, not a cryptographic hash.
//
// Errors: none; all inputs and seeds are valid.
func OwenScrambleU64(x uint64, seed uint64) uint64 {
	y := x
	for j := uint(0); j < 64; j++ {
		var prefix uint64
		if j > 0 {
			prefix = x >> (64 - j)
		}
		key := prefix | (uint64(1) << j)
		flip := Mix64(seed^Mix64(key)) >> 63
		y ^= flip << (63 - j)
	}
	return y
}

// OwenVanDerCorput returns OwenScrambleU64(reverse_bits(n), seed)/2^64
// truncated to T. The dimensionless result is in [0, 1). Keep seed fixed
// across the sequence; index zero need not give zero.
//
// Errors: none; all indices and seeds are valid.
func OwenVanDerCorput[T Float](n uint64, seed uint64) T {
	return unitFromFixed[T](OwenScrambleU64(bits.Reverse64(n), seed))
}
