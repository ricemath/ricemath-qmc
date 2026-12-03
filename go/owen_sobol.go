package qmc

import "math/bits"

// scrambledSobolDirections derives this crate's own directions from Q8:
// primitive GF(2) polynomials by degree and value, with odd hash initial values.
// This private basis serves the scrambling functions until the plain Sobol port.
var scrambledSobolDirections = makeScrambledSobolDirections()

func makeScrambledSobolDirections() [MaxDimension][64]uint64 {
	var out [MaxDimension][64]uint64
	for k := range out[0] {
		out[0][k] = uint64(1) << (63 - k)
	}
	j := 1
	for degree := uint(1); j < MaxDimension; degree++ {
		for poly := uint32(1)<<degree | 1; poly < uint32(1)<<(degree+1) && j < MaxDimension; poly += 2 {
			if !scrambledPrimitive(poly, degree) {
				continue
			}
			out[j] = scrambledDirections(j, degree, poly)
			j++
		}
	}
	return out
}

// The residue x has full order 2^degree-1 exactly for a primitive polynomial.
func scrambledPrimitive(poly uint32, degree uint) bool {
	order := uint32(1)<<degree - 1
	x := uint32(1)
	for k := uint32(1); k <= order; k++ {
		x <<= 1
		if x&(uint32(1)<<degree) != 0 {
			x ^= poly
		}
		if x == 1 {
			return k == order
		}
	}
	return false
}

func scrambledDirections(j int, degree uint, poly uint32) [64]uint64 {
	var m [64]uint64
	for k := uint(1); k <= degree; k++ {
		m[k-1] = 2*(Mix64(uint64(j)<<8|uint64(k))%(uint64(1)<<(k-1))) + 1
	}
	for k := degree + 1; k <= 64; k++ {
		earlier := m[k-degree-1]
		value := earlier ^ (earlier << degree)
		for i := uint(1); i < degree; i++ {
			if (poly>>(degree-i))&1 != 0 {
				value ^= m[k-i-1] << i
			}
		}
		m[k-1] = value
	}
	for k := range m {
		m[k] <<= 63 - k
	}
	return m
}

func scrambledSobolCoordinate(n uint64, j int) uint64 {
	var x uint64
	for n != 0 {
		x ^= scrambledSobolDirections[j][bits.TrailingZeros64(n)]
		n &= n - 1
	}
	return x
}

// OwenSobolPoint writes OwenScrambleU64(x_j, DimensionSeed(seed, j))/2^64,
// truncated to T, where x_j is the natural-order Sobol coordinate of n using
// this crate's own direction numbers. Coordinates are dimensionless in [0, 1).
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// An error leaves out unchanged.
func OwenSobolPoint[T Float](n uint64, seed uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		x := scrambledSobolCoordinate(n, j)
		out[j] = unitFromFixed[T](OwenScrambleU64(x, DimensionSeed(seed, j)))
	}
	return nil
}

// DigitalShiftSobolPoint writes (x_j XOR Mix64(DimensionSeed(seed, j)))/2^64,
// truncated to T, where x_j is this crate's natural-order Sobol coordinate.
// Coordinates are dimensionless in [0, 1); the shift preserves the net property.
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// An error leaves out unchanged.
func DigitalShiftSobolPoint[T Float](n uint64, seed uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		x := scrambledSobolCoordinate(n, j)
		out[j] = unitFromFixed[T](x ^ Mix64(DimensionSeed(seed, j)))
	}
	return nil
}

func linearMatrixScramble(x, seed uint64) uint64 {
	var y uint64
	for r := uint(0); r < 64; r++ {
		var mask uint64
		if r > 0 {
			mask = ^uint64(0) << (64 - r)
		}
		w := Mix64(seed^Mix64(uint64(r)+1)) & mask
		bit := ((x >> (63 - r)) & 1) ^ uint64(bits.OnesCount64(x&w)&1)
		y |= bit << (63 - r)
	}
	return y
}

// LmsSobolPointU64 writes L_s(x_j) XOR Mix64(s), s = DimensionSeed(seed, j).
// L_s has a unit diagonal; row r has the r leading bits of Mix64(s ^ Mix64(r+1)).
// Each output is a fixed-point numerator in units of 2^-64; x_j is this crate's
// natural-order Sobol coordinate. The triangular matrix preserves the net property.
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// An error leaves out unchanged.
func LmsSobolPointU64(n uint64, seed uint64, out []uint64) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		s := DimensionSeed(seed, j)
		out[j] = linearMatrixScramble(scrambledSobolCoordinate(n, j), s) ^ Mix64(s)
	}
	return nil
}

// LmsSobolPoint writes LmsSobolPointU64(n, seed)/2^64 truncated to T,
// giving dimensionless coordinates in [0, 1) with the same net property.
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// An error leaves out unchanged.
func LmsSobolPoint[T Float](n uint64, seed uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	var buffer [MaxDimension]uint64
	values := buffer[:len(out)]
	if err := LmsSobolPointU64(n, seed, values); err != nil {
		return err
	}
	for j, v := range values {
		out[j] = unitFromFixed[T](v)
	}
	return nil
}
