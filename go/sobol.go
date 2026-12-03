package qmc

import "math/bits"

// SobolPointU64 writes XOR_k v_jk for the set bits k of the natural index n.
// Directions are this crate's own; outputs have units of 2^-64.
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// Validation completes before any output changes.
func SobolPointU64(n uint64, out []uint64) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		out[j] = scrambledSobolCoordinate(n, j)
	}
	return nil
}

// SobolPoint writes SobolPointU64(n)/2^64 truncated downward to T.
// Coordinates are dimensionless in [0, 1), in natural index order.
// Errors: *InvalidInputError named "out" unless len(out) is 1 through 1000.
// Validation completes before any output changes.
func SobolPoint[T Float](n uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		out[j] = unitFromFixed[T](scrambledSobolCoordinate(n, j))
	}
	return nil
}

func checkInterlacedSobol(alpha uint32, length int) error {
	if alpha < 1 || alpha > 4 {
		return &InvalidInputError{Name: "alpha", Reason: "the interlacing factor must be 1 to 4"}
	}
	return checkOutLen(length, MaxDimension/int(alpha))
}

func interlacedSobolCoordinate(n uint64, j, components int) uint64 {
	var parts [4]uint64
	for i := 0; i < components; i++ {
		parts[i] = scrambledSobolCoordinate(n, j*components+i)
	}
	var value uint64
	for position := 0; position < 64; position++ {
		bit := (parts[position%components] >> (63 - position/components)) & 1
		value = (value << 1) | bit
	}
	return value
}

// InterlacedSobolPointU64 moves top bit b of component i to bit alpha*b+i,
// interlacing Sobol coordinates j*alpha+i and keeping the top 64 bits.
// Outputs have units of 2^-64. Alpha one gives SobolPointU64.
// Errors, checked before writing: *InvalidInputError "alpha" unless 1 to 4,
// then "out" unless nonempty with len(out)*alpha <= 1000.
func InterlacedSobolPointU64(n uint64, alpha uint32, out []uint64) error {
	if err := checkInterlacedSobol(alpha, len(out)); err != nil {
		return err
	}
	for j := range out {
		out[j] = interlacedSobolCoordinate(n, j, int(alpha))
	}
	return nil
}

// InterlacedSobolPoint writes InterlacedSobolPointU64(n, alpha)/2^64,
// truncated downward to T, giving dimensionless coordinates in [0, 1).
// Errors, checked before writing: *InvalidInputError "alpha" unless 1 to 4,
// then "out" unless nonempty with len(out)*alpha <= 1000.
func InterlacedSobolPoint[T Float](n uint64, alpha uint32, out []T) error {
	if err := checkInterlacedSobol(alpha, len(out)); err != nil {
		return err
	}
	for j := range out {
		out[j] = unitFromFixed[T](interlacedSobolCoordinate(n, j, int(alpha)))
	}
	return nil
}

func sobolTableCoordinate(n uint64, directions *[64]uint64) uint64 {
	var value uint64
	for n != 0 {
		value ^= directions[bits.TrailingZeros64(n)]
		n &= n - 1
	}
	return value
}

// SobolPointU64With writes XOR_k w_jk selected by n XOR (n>>1), where
// w_jk are the table's cumulative directions. Results equal SobolPointU64,
// in units of 2^-64. A shorter output selects a coordinate prefix.
// Errors: *InvalidInputError "out" for an empty output or a length above
// the active table dimension; the output is unchanged on error.
func SobolPointU64With[T Float](table *SobolTable[T], n uint64, out []uint64) error {
	if err := checkOutLen(len(out), table.dim); err != nil {
		return err
	}
	for j := range out {
		out[j] = sobolTableCoordinate(n^(n>>1), &table.directions[j])
	}
	return nil
}

// SobolPointWith writes SobolPointU64With(table, n)/2^64 truncated to T.
// Coordinates are dimensionless in [0, 1), equal to SobolPoint.
// Errors: *InvalidInputError "out" for an empty output or a length above
// the active table dimension; the output is unchanged on error.
func SobolPointWith[T Float](table *SobolTable[T], n uint64, out []T) error {
	if err := checkOutLen(len(out), table.dim); err != nil {
		return err
	}
	for j := range out {
		out[j] = unitFromFixed[T](sobolTableCoordinate(n^(n>>1), &table.directions[j]))
	}
	return nil
}

// SobolPointsWith writes count natural-order points starting at start, as rows
// of the table's active dimension. Each increment XORs w_j,trailingOnes(n).
// Coordinates are dimensionless in [0, 1), truncated downward to T.
// Errors, checked before writing: *InvalidInputError "count" if count is
// negative or count*dim exceeds int; *LengthMismatchError "out" for an
// incorrect length; *InvalidInputError "start" if the last index exceeds uint64.
// An empty batch with an empty output is valid even at the maximum index.
func SobolPointsWith[T Float](table *SobolTable[T], start uint64, count int, out []T) error {
	if count < 0 || (table.dim != 0 && count > int(^uint(0)>>1)/table.dim) {
		return &InvalidInputError{Name: "count", Reason: "count times dimension must fit in usize"}
	}
	expected := count * table.dim
	if len(out) != expected {
		return &LengthMismatchError{Name: "out", Expected: expected, Got: len(out)}
	}
	if count == 0 {
		return nil
	}
	if nonNegU64(count-1) > ^uint64(0)-start {
		return &InvalidInputError{Name: "start", Reason: "the last index must fit in u64"}
	}
	var state [MaxDimension]uint64
	for j := 0; j < table.dim; j++ {
		state[j] = sobolTableCoordinate(start^(start>>1), &table.directions[j])
	}
	n := start
	for row := 0; row < count; row++ {
		if row != 0 {
			bit := bits.TrailingZeros64(^n)
			for j := 0; j < table.dim; j++ {
				state[j] ^= table.directions[j][bit]
			}
			n++
		}
		for j := 0; j < table.dim; j++ {
			out[row*table.dim+j] = unitFromFixed[T](state[j])
		}
	}
	return nil
}
