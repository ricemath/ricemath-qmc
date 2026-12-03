package qmc

import (
	"math"
	"math/bits"
	"testing"
)

func TestOwenScrambleU64Replays(t *testing.T) {
	r := replayIntegers(t, "owen_scramble_u64", func(c *Case) ([]uint64, error) { return []uint64{OwenScrambleU64(c.N, c.B)}, nil })
	if r != (Report{Rows: 36}) {
		t.Fatal(r)
	}
}

func TestOwenVanDerCorputReplays(t *testing.T) {
	owenRows[float32](t)
	owenRows[float64](t)
}

func owenRows[T Float](t *testing.T) {
	t.Helper()
	r := replayPoints(t, "owen_van_der_corput", func(c *Case) ([]T, error) { return []T{OwenVanDerCorput[T](c.N, c.B)}, nil })
	if r != (Report{Rows: 90}) {
		t.Fatal(r)
	}
}

func TestOwenScrambleU64Bijection(t *testing.T) {
	for _, shift := range []uint{0, 52} {
		seen := make(map[uint64]bool, 4096)
		for x := range uint64(4096) {
			seen[OwenScrambleU64(x<<shift, 5)] = true
		}
		if len(seen) != 4096 {
			t.Fatalf("shift %d: %d distinct", shift, len(seen))
		}
	}
}

func TestOwenScrambleU64Nested(t *testing.T) {
	for _, x := range []uint64{0, 1, 1 << 63, 0x0123456789ABCDEF, math.MaxUint64} {
		for _, j := range []uint{1, 8, 33, 63} {
			a, b := OwenScrambleU64(x, 9), OwenScrambleU64(x^(1<<(63-j)), 9)
			if a>>(64-j) != b>>(64-j) || (a>>(63-j))&1 == (b>>(63-j))&1 {
				t.Fatalf("x=%d j=%d", x, j)
			}
		}
	}
	if OwenScrambleU64(0, 9)>>63 == OwenScrambleU64(1<<63, 9)>>63 {
		t.Fatal("top bit lost")
	}
}

func TestOwenVanDerCorputStratified(t *testing.T) {
	for _, seed := range []uint64{0, 1, 77} {
		for _, m := range []uint{1, 4, 10} {
			count := 1 << m
			values, strata := make([]uint64, count), make(map[uint64]bool, count)
			for n := range values {
				b := OwenScrambleU64(bits.Reverse64(uint64(n)), seed)
				values[n], strata[b>>(64-m)] = b, true
				if OwenVanDerCorput[float64](uint64(n), seed) != UnitFromU64[float64](b) {
					t.Fatal("conversion mismatch")
				}
			}
			if len(strata) != count || !isNetBase2(values, 1, m, 0) {
				t.Fatalf("seed=%d m=%d", seed, m)
			}
		}
	}
}

func TestOwenVanDerCorputFixedPointConversion(t *testing.T) {
	for _, n := range []uint64{0, 1, 2, 3, 1 << 32, (1 << 53) + 1, math.MaxUint64} {
		for _, seed := range []uint64{0, 1, 77, math.MaxUint64} {
			b := OwenScrambleU64(bits.Reverse64(n), seed)
			single, double := OwenVanDerCorput[float32](n, seed), OwenVanDerCorput[float64](n, seed)
			if single != UnitFromU64[float32](b) || double != UnitFromU64[float64](b) || !inUnitInterval(float64(single)) || !inUnitInterval(double) {
				t.Fatalf("n=%d seed=%d", n, seed)
			}
		}
	}
}
