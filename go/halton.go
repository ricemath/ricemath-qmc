package qmc

// MaxDimension is the largest supported dimension of a Halton point.
const MaxDimension = 1000

// haltonPrimes computes the first MaxDimension primes by trial division once.
// Keeping this private avoids caller mutation of the coordinate bases.
var haltonPrimes = makeHaltonPrimes()

func makeHaltonPrimes() [MaxDimension]uint32 {
	var primes [MaxDimension]uint32
	count := 0
	for candidate := uint32(2); count < len(primes); candidate++ {
		prime := true
		for _, p := range primes[:count] {
			if p*p > candidate {
				break
			}
			if candidate%p == 0 {
				prime = false
				break
			}
		}
		if prime {
			primes[count] = candidate
			count++
		}
	}
	return primes
}

// NthPrime returns the integer base p_j of Halton coordinate j, with p_0 = 2.
// j is a zero-based coordinate index, not a prime value.
//
// Errors: *InvalidInputError named "j" when j < 0 or j >= MaxDimension.
func NthPrime(j int) (uint32, error) {
	if j < 0 || j >= MaxDimension {
		return 0, &InvalidInputError{Name: "j", Reason: "must be below MAX_DIMENSION"}
	}
	return haltonPrimes[j], nil
}

// HaltonPoint writes out[j] = sum_i d_i/p_j^(i+1), truncated to T,
// where d_i are the base-p_j digits of n. Coordinates are dimensionless in
// [0, 1); len(out) specifies the dimension and index zero is the origin.
//
// Errors: *InvalidInputError named "out" when len(out) is zero or exceeds
// MaxDimension. Validation completes before any output is changed.
func HaltonPoint[T Float](n uint64, out []T) error {
	if err := checkOutLen(len(out), MaxDimension); err != nil {
		return err
	}
	for j := range out {
		num, den := digitsReversed(n, haltonPrimes[j])
		out[j] = truncateRatio[T](num, den)
	}
	return nil
}
