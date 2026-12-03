package qmc

// Mix64 is the output step of SplitMix64, a bijection of uint64 (integer bit
// patterns, not unit-interval floats; not a cryptographic hash).
//
// z = x + 0x9E3779B97F4A7C15; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9;
// z = (z ^ (z >> 27)) * 0x94D049BB133111EB; Mix64(x) = z ^ (z >> 31), all
// arithmetic modulo 2^64.
//
// Errors: none.
func Mix64(x uint64) uint64 {
	z := x + 0x9E3779B97F4A7C15
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

// DimensionSeed returns the seed of coordinate j of a scrambled point with the
// caller seed: Mix64(seed ^ Mix64(j + 1)), the addition modulo 2^64. The
// result is a uint64 seed, not a sample in [0, 1). j is a zero-based index with
// no dimension check; a negative j converts to uint64 as in two's complement.
//
// Errors: none.
func DimensionSeed(seed uint64, j int) uint64 {
	return Mix64(seed ^ Mix64(indexBits(j)+1))
}

// indexBits is j as a uint64 in two's complement, without an unchecked conversion.
func indexBits(j int) uint64 {
	if j >= 0 {
		return uint64(j)
	}
	return ^nonNegU64(-(j + 1))
}

// nonNegU64 is n as a uint64 for n >= 0; a negative n gives 0 (never used so).
func nonNegU64(n int) uint64 {
	if n >= 0 {
		return uint64(n)
	}
	return 0
}
