package qmc

// Rank-1 lattice rules: the points frac(n g / N), the Korobov generating vector,
// the random shift, the component-by-component construction, the criterion and
// the embedded base-2 sequence. All products are formed in 128 bits.

import (
	"math"
	"math/bits"
)

// maxDimension is the largest dimension of a lattice vector.
const maxDimension = 1000

// maxCbcPoints is the largest point count of the CBC construction and the criterion.
const maxCbcPoints = 1 << 20

// finiteCriterion makes an overflowed criterion an error of the weights, never a NaN or an infinity.
func finiteCriterion[T Float](value T) (T, error) {
	if !isFinite(value) {
		return 0, invalid("weights", "the criterion overflows")
	}
	return value, nil
}

func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func mismatch(name string, expected, got int) error {
	return &LengthMismatchError{Name: name, Expected: expected, Got: got}
}

func checkNPoints(nPoints uint64) error {
	if nPoints == 0 {
		return invalid("n_points", "must be at least 1")
	}
	return nil
}

// checkLattice runs the checks of LatticePoint in order.
func checkLattice(nPoints uint64, generator []uint64, outLen int) error {
	if err := checkNPoints(nPoints); err != nil {
		return err
	}
	if outLen == 0 {
		return invalid("out", "the length (the dimension) must be at least 1")
	}
	if len(generator) != outLen {
		return mismatch("generator", outLen, len(generator))
	}
	return nil
}

// residue returns ((n mod N) * (g mod N)) mod N, the product in 128 bits. N >= 1.
func residue(n, nPoints, g uint64) uint64 {
	hi, lo := bits.Mul64(n%nPoints, g%nPoints)
	_, rem := bits.Div64(hi, lo, nPoints)
	return rem
}

// LatticePoint writes the point n of a rank-1 lattice rule with nPoints points.
//
// Coordinate j is ((n mod N) * (generator[j] mod N) mod N) / N, with N = nPoints,
// truncated to T. The product is formed in 128 bits. Every n is allowed: the
// point set has period N, and each coordinate is a dimensionless value in [0, 1).
//
// Errors: *InvalidInputError "n_points" when nPoints is 0, "out" when out is
// empty; *LengthMismatchError "generator" when generator and out differ in
// length. A failed check does not change out.
func LatticePoint[T Float](n, nPoints uint64, generator []uint64, out []T) error {
	if err := checkLattice(nPoints, generator, len(out)); err != nil {
		return err
	}
	for j, g := range generator {
		out[j] = truncateRatio[T](u128{0, residue(n, nPoints, g)}, u128{0, nPoints})
	}
	return nil
}

// KorobovGenerator writes the Korobov generating vector (1, a, a^2, ...) modulo
// nPoints: out[j] = a^j mod nPoints, so out[0] = 1 mod nPoints. Each entry is the
// previous one times a, modulo nPoints, with the product formed in 128 bits. An
// empty out is allowed. Entries are integer residues, not coordinates.
//
// Errors: *InvalidInputError "n_points" when nPoints is 0; out is not changed then.
func KorobovGenerator(a, nPoints uint64, out []uint64) error {
	if err := checkNPoints(nPoints); err != nil {
		return err
	}
	value := 1 % nPoints
	for j := range out {
		out[j] = value
		hi, lo := bits.Mul64(value, a)
		_, value = bits.Div64(hi, lo, nPoints)
	}
	return nil
}

// ShiftedLatticePoint writes the point n of a rank-1 lattice rule with a shift modulo 1.
//
// The shift is the fixed-point value D_j = floor(shift[j] * 2^64) (bits below
// 2^-64 are dropped). With r_j = ((n mod N) * (generator[j] mod N)) mod N and
// M = N * 2^64, coordinate j is (r_j * 2^64 + D_j * N) mod M over M, truncated
// to T: the exact value of frac(n g_j / N + D_j / 2^64), dimensionless in [0, 1).
//
// Errors, in order: the checks of LatticePoint; *LengthMismatchError "shift"
// when shift and out differ in length; *InvalidInputError "shift" when a shift
// is not finite or is outside [0, 1) (-0 counts as 0). A failed check does not
// change out.
func ShiftedLatticePoint[T Float](n, nPoints uint64, generator []uint64, shift, out []T) error {
	if err := checkLattice(nPoints, generator, len(out)); err != nil {
		return err
	}
	if len(shift) != len(out) {
		return mismatch("shift", len(out), len(shift))
	}
	for _, s := range shift {
		if !isFinite(s) || s < 0 || s >= 1 {
			return invalid("shift", "must be finite and in [0, 1)")
		}
	}
	modulus := u128{nPoints, 0}
	for j, g := range generator {
		out[j] = truncateRatio[T](shiftedNumerator(residue(n, nPoints, g), shift[j], nPoints), modulus)
	}
	return nil
}

// fixedShift returns floor(shift * 2^64) for 0 <= shift < 1 (exact).
func fixedShift[T Float](shift T) uint64 {
	b := math.Float64bits(toF64(shift))
	exponent := (b >> 52) & 0x7ff
	significand := b&(1<<52-1) | 1<<52
	switch {
	case exponent < 959:
		return 0
	case exponent < 1011:
		return significand >> (1011 - exponent)
	}
	return significand << (exponent - 1011)
}

// shiftedNumerator returns (r * 2^64 + D * N) mod (N * 2^64), D = floor(shift * 2^64).
// a = r * 2^64 and b = D * N are below M, and a + b can pass 2^128 - 1, so the
// sum is a + b when a < M - b, else a - (M - b).
func shiftedNumerator[T Float](r uint64, shift T, nPoints uint64) u128 {
	m := u128{nPoints, 0}
	hi, lo := bits.Mul64(fixedShift(shift), nPoints)
	b := u128{hi, lo}
	a := u128{r, 0}
	gap := m.sub(b)
	if a.less(gap) {
		return a.add(b)
	}
	return a.sub(gap)
}

// cbcQ returns q(r) = (6 r^2 - 6 r n + n^2) / n^2 in T.
func cbcQ[T Float](r, n uint64) T {
	square := n * n
	term := 6 * r * (n - r)
	if square >= term {
		return fromU64[T](square-term) / fromU64[T](square)
	}
	return -fromU64[T](term-square) / fromU64[T](square)
}

func gcd(a, b uint64) uint64 {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func checkWeights[T Float](weights []T) error {
	for _, w := range weights {
		if !isFinite(w) || w < 0 {
			return invalid("weights", "must be finite and nonnegative")
		}
	}
	return nil
}

func checkCbc[T Float](n uint64, weights []T, outLen, workLen int) error {
	if n < 2 || n > maxCbcPoints {
		return invalid("n_points", "must be in 2..=2^20")
	}
	if len(weights) == 0 || len(weights) > maxDimension {
		return invalid("weights", "dimension must be in 1..=MAX_DIMENSION")
	}
	if outLen != len(weights) {
		return mismatch("out", len(weights), outLen)
	}
	if workLen != int(n) {
		return mismatch("work", int(n), workLen)
	}
	return checkWeights(weights)
}

// CbcGenerator constructs a rank-1 lattice vector component by component.
//
// It minimizes e2 = -1 + sum_k prod_j (1 + weights[j] * q(k * out[j] mod n)) / n,
// where n = nPoints and q(r) = (6 r^2 - 6 r n + n^2) / n^2. The first component
// is 1. Each later component is the smallest coprime candidate in 1..n/2 that
// attains the minimum, ties resolved downward. work holds the running products
// (length nPoints); the search is quadratic in nPoints, and for float32 the
// ranking recomputes float64 prefix products. The result is the criterion e2
// (dimensionless), not a coordinate.
//
// Errors: *InvalidInputError for nPoints outside 2..=2^20, a dimension outside
// 1..=1000, or negative or non-finite weights; *LengthMismatchError for out
// differing from weights in length or work differing from nPoints in length.
// Checks precede all writes.
func CbcGenerator[T Float](nPoints uint64, weights []T, out []uint64, work []T) (T, error) {
	if err := checkCbc(nPoints, weights, len(out), len(work)); err != nil {
		return 0, err
	}
	for k := range work {
		work[k] = 1
	}
	for j, weight := range weights {
		best := uint64(1)
		if j != 0 && weight > 0 {
			best = cbcBest(nPoints, work, weights[:j], out[:j])
		}
		out[j] = best
		for k := range work {
			q := cbcQ[T](uint64(k)*best%nPoints, nPoints)
			work[k] *= 1 + T(weight*q)
		}
	}
	return finiteCriterion(criterion(work, nPoints))
}

// criterion returns sum(work) / n - 1.
func criterion[T Float](work []T, n uint64) T {
	var sum T
	for _, x := range work {
		sum += x
	}
	return sum/fromU64[T](n) - 1
}

// cbcBest returns the smallest coprime z in 1..n/2 with the least score.
func cbcBest[T Float](n uint64, work, weights []T, vector []uint64) uint64 {
	best, minimum := uint64(1), math.Inf(1)
	for z := uint64(1); z <= n/2; z++ {
		if gcd(z, n) != 1 {
			continue
		}
		score, scale := cbcScore(n, z, work, weights, vector)
		if score < minimum-32*0x1p-52*scale {
			best, minimum = z, score
		}
	}
	return best
}

// cbcScore returns the sum of the terms of candidate z and the sum of their absolute values.
func cbcScore[T Float](n, z uint64, work, weights []T, vector []uint64) (sum, scale float64) {
	for k := range work {
		var value float64
		if is32[T]() {
			value = 1
			for i, w := range weights {
				value *= 1 + float64(toF64(w)*cbcQ[float64](uint64(k)*vector[i]%n, n))
			}
		} else {
			value = toF64(work[k])
		}
		term := value * cbcQ[float64](uint64(k)*z%n, n)
		sum += term
		scale += math.Abs(term)
	}
	return sum, scale
}

// LatticeCriterion evaluates the weighted squared L2 criterion of a rank-1 lattice vector.
//
// e2 = -1 + sum_k prod_j (1 + weights[j] * q(k * (generator[j] mod n) mod n)) / n,
// with q as in CbcGenerator. Products are formed in ascending dimension order and
// the sum in ascending point order. The result is dimensionless.
//
// Errors: *InvalidInputError "n_points" outside 2..=2^20, "generator" when empty
// or longer than 1000, "weights" for negative or non-finite weights;
// *LengthMismatchError "weights" when the lengths differ.
func LatticeCriterion[T Float](nPoints uint64, generator []uint64, weights []T) (T, error) {
	if nPoints < 2 || nPoints > maxCbcPoints {
		return 0, invalid("n_points", "must be in 2..=2^20")
	}
	if len(generator) == 0 || len(generator) > maxDimension {
		return 0, invalid("generator", "dimension must be in 1..=MAX_DIMENSION")
	}
	if len(generator) != len(weights) {
		return 0, mismatch("weights", len(generator), len(weights))
	}
	if err := checkWeights(weights); err != nil {
		return 0, err
	}
	var sum T
	for k := range nPoints {
		product := T(1)
		for j, g := range generator {
			product *= 1 + T(weights[j]*cbcQ[T](residue(k, nPoints, g), nPoints))
		}
		sum += product
	}
	return finiteCriterion(sum/fromU64[T](nPoints) - 1)
}

// checkEmbedded runs the checks of the embedded sequence and returns 2^mMax.
func checkEmbedded(mMax uint32, generator []uint64, outLen int) (uint64, error) {
	if mMax < 1 || mMax > 63 {
		return 0, invalid("m_max", "must be in 1..=63")
	}
	modulus := uint64(1) << mMax
	return modulus, checkLattice(modulus, generator, outLen)
}

// EmbeddedLatticePoint writes the point i of an extensible base-2 rank-1 lattice
// sequence, truncated to T.
//
// With k the reversal of the lowest mMax bits of i, coordinate j is
// ((k * (generator[j] mod 2^mMax)) mod 2^mMax) / 2^mMax, truncated, the product
// formed in 128 bits. Every i and generator entry is accepted; indices repeat
// with period 2^mMax. Coordinates are dimensionless values in [0, 1).
//
// Errors, in order: *InvalidInputError "m_max" outside 1..=63, "out" for an
// empty output, then *LengthMismatchError "generator" for unequal lengths. A
// failed check leaves out unchanged.
func EmbeddedLatticePoint[T Float](i uint64, mMax uint32, generator []uint64, out []T) error {
	modulus, err := checkEmbedded(mMax, generator, len(out))
	if err != nil {
		return err
	}
	k := bits.Reverse64(i) >> (64 - mMax)
	for j, g := range generator {
		out[j] = truncateRatio[T](u128{0, residue(k, modulus, g)}, u128{0, modulus})
	}
	return nil
}

// EmbeddedLatticePointU64 writes the exact integer numerators of the sequence of
// EmbeddedLatticePoint. The denominator is 2^mMax; each output is
// (k * (generator[j] mod 2^mMax)) mod 2^mMax, k the reversal of the lowest mMax
// bits of i.
//
// Errors: the same as EmbeddedLatticePoint.
func EmbeddedLatticePointU64(i uint64, mMax uint32, generator, out []uint64) error {
	modulus, err := checkEmbedded(mMax, generator, len(out))
	if err != nil {
		return err
	}
	k := bits.Reverse64(i) >> (64 - mMax)
	for j, g := range generator {
		out[j] = residue(k, modulus, g)
	}
	return nil
}
