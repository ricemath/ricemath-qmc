package qmc

import (
	"math"
	"testing"
)

func TestHaltonPointReplays(t *testing.T) {
	haltonRows[float32](t)
	haltonRows[float64](t)
}

func haltonRows[T Float](t *testing.T) {
	t.Helper()
	r := replayPoints(t, "halton_point", func(c *Case) ([]T, error) { out := make([]T, c.Dim); err := HaltonPoint(c.N, out); return out, err })
	if r != (Report{Rows: 4962, ErrorRows: 2, XRows: 640}) {
		t.Fatal(r)
	}
}

func TestNthPrimeReplays(t *testing.T) {
	r := replayIntegers(t, "nth_prime", func(c *Case) ([]uint64, error) {
		if c.N > math.MaxInt {
			t.Fatal("fixture prime index exceeds int")
			return nil, nil
		}
		p, err := NthPrime(int(c.N))
		return []uint64{uint64(p)}, err
	})
	if r != (Report{Rows: 7, ErrorRows: 1}) {
		t.Fatal(r)
	}
}

func TestNthPrimeFirstPrimes(t *testing.T) {
	last := uint32(1)
	for j := range MaxDimension {
		p, err := NthPrime(j)
		if err != nil || p <= last || !trialPrime(p) {
			t.Fatalf("j=%d p=%d err=%v", j, p, err)
		}
		for q := last + 1; q < p; q++ {
			if trialPrime(q) {
				t.Fatalf("missing prime %d", q)
			}
		}
		last = p
	}
	for _, j := range []int{-1, MaxDimension, math.MaxInt} {
		_, err := NthPrime(j)
		if !errorMatches("invalid:j", err) {
			t.Fatalf("j=%d: %v", j, err)
		}
	}
}

func trialPrime(p uint32) bool {
	for d := uint32(2); d*d <= p; d++ {
		if p%d == 0 {
			return false
		}
	}
	return p >= 2
}

func TestHaltonPointCoordinates(t *testing.T) {
	for _, n := range []uint64{0, 1, 2, 17, 12345, 1 << 50, math.MaxUint64} {
		long, short, one := make([]float64, 40), make([]float64, 3), make([]float32, 1)
		if err := HaltonPoint(n, long); err != nil {
			t.Fatal(err)
		}
		if err := HaltonPoint(n, short); err != nil {
			t.Fatal(err)
		}
		if err := HaltonPoint(n, one); err != nil {
			t.Fatal(err)
		}
		if long[0] != VanDerCorput[float64](n) || one[0] != VanDerCorput[float32](n) {
			t.Fatal("coordinate zero")
		}
		for j, v := range long {
			base, err := NthPrime(j)
			if err != nil {
				t.Fatal(err)
			}
			want, err := RadicalInverse[float64](n, base)
			if err != nil || v != want || (j < len(short) && short[j] != v) {
				t.Fatalf("n=%d j=%d", n, j)
			}
		}
	}
}

func TestHaltonPointStratified(t *testing.T) {
	cols := [3][]float64{make([]float64, 256), make([]float64, 243), make([]float64, 125)}
	for n := range 486 {
		var p [3]float64
		if err := HaltonPoint(uint64(n), p[:]); err != nil {
			t.Fatal(err)
		}
		for j := range cols {
			if n < len(cols[j]) {
				cols[j][n] = p[j]
			}
		}
	}
	for j, col := range cols {
		if !stratified(col, uint64(len(col))) {
			t.Fatalf("coordinate %d", j)
		}
	}
}

func TestHaltonPointBadDimensionUnchanged(t *testing.T) {
	out := make([]float64, MaxDimension+1)
	for j := range out {
		out[j] = 0.25
	}
	if !errorMatches("invalid:out", HaltonPoint(3, out)) {
		t.Fatal("bad dimension accepted")
	}
	for _, v := range out {
		if v != 0.25 {
			t.Fatal("output changed")
		}
	}
	if !errorMatches("invalid:out", HaltonPoint[float32](3, nil)) {
		t.Fatal("empty output accepted")
	}
}
