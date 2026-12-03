package qmc

import (
	"math"
	"testing"
)

func TestTruncationNeverRoundsUp(t *testing.T) {
	if truncateRatio[float64](u128{0, 0}, u128{0, 7}) != 0 || truncateRatio[float64](u128{0, 1}, u128{0, 2}) != 0.5 {
		t.Fatal("0 or 1/2")
	}
	third := truncateRatio[float64](u128{0, 1}, u128{0, 3})
	if third != 1.0/3.0 {
		t.Fatalf("1/3 gives %v", third)
	}
	// Round to nearest gives the value above for 1/5 in float64 and 2/3 in float32.
	fifth := truncateRatio[float64](u128{0, 1}, u128{0, 5})
	if !(fifth < 0.2) || math.Float64bits(fifth)+1 != math.Float64bits(0.2) {
		t.Fatalf("1/5 gives %v", fifth)
	}
	if two3 := truncateRatio[float32](u128{0, 2}, u128{0, 3}); !(two3 < float32(2.0)/3) {
		t.Fatalf("2/3 gives %v", two3)
	}
	if unitFromFixed[float32](math.MaxUint64) != 1-0x1p-24 || unitFromFixed[float64](math.MaxUint64) != 1-0x1p-53 {
		t.Fatal("2^64 - 1 over 2^64")
	}
	if unitFromFixed[float64](1) != math.Float64frombits((1023-64)<<52) {
		t.Fatal("1 over 2^64")
	}
	den := u128{math.MaxUint64, math.MaxUint64}
	if !(truncateRatio[float64](den.sub(u128{0, 1}), den) < 1) {
		t.Fatal("(2^128-2)/(2^128-1) reaches 1")
	}
	if truncateRatio[float32](u128{0, 1}, den) != math.Float32frombits(1<<21) {
		t.Fatal("1/(2^128-1) in float32")
	}
}

func TestU128Arithmetic(t *testing.T) {
	a := u128{0, math.MaxUint64}
	if a.add(u128{0, 1}) != (u128{1, 0}) || (u128{1, 0}).sub(u128{0, 1}) != a || !a.less(u128{1, 0}) || (u128{1, 0}).less(a) {
		t.Fatal("u128")
	}
}
