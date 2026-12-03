package qmc

import (
	"errors"
	"math"
	"math/big"
	"math/bits"
	"testing"
)

var radicalSamples = []uint64{0, 1, 2, 3, 1000, 12345, 1 << 40, (1 << 53) + 1, math.MaxUint64 - 1, math.MaxUint64}

func radicalBase(t testing.TB, c *Case) uint32 {
	t.Helper()
	if c.A > math.MaxUint32 {
		t.Fatal("fixture base exceeds uint32")
		return 0
	}
	return uint32(c.A)
}

func TestRadicalInverseReplays(t *testing.T) {
	radicalPointRows[float32](t)
	radicalPointRows[float64](t)
}

func radicalPointRows[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name string
		call func(*Case) ([]T, error)
		want Report
	}{
		{"radical_inverse", func(c *Case) ([]T, error) { v, err := RadicalInverse[T](c.N, radicalBase(t, c)); return []T{v}, err }, Report{Rows: 302, ErrorRows: 2, XRows: 300}},
		{"van_der_corput", func(c *Case) ([]T, error) { return []T{VanDerCorput[T](c.N)}, nil }, Report{Rows: 30, XRows: 20}},
		{"unit_from_u64", func(c *Case) ([]T, error) { return []T{UnitFromU64[T](c.N)}, nil }, Report{Rows: 13, XRows: 13}},
	}
	for _, tc := range cases {
		if got := replayPoints(t, tc.name, tc.call); got != tc.want {
			t.Errorf("%s: %+v, want %+v", tc.name, got, tc.want)
		}
	}
}

func TestRadicalInverseExactReplays(t *testing.T) {
	// The shared uint64 replay cannot represent the wide fractions of this API.
	var report Report
	for _, g := range groups(t, readFile(t, "integers.tsv"), "radical_inverse_exact") {
		num, den, err := RadicalInverseExact(g.c.N, radicalBase(t, &g.c))
		if g.hasErr {
			report.Rows++
			report.ErrorRows++
			if !errorMatches(g.errCode, err) {
				t.Errorf("%s: %v", g.at, err)
			}
			continue
		}
		report.Rows += len(g.outputs)
		if err != nil {
			t.Fatal(err)
		}
		for j, got := range []*big.Int{num, den} {
			want, ok := new(big.Int).SetString(g.outputs[j][0], 10)
			if !ok || got.Cmp(want) != 0 {
				t.Errorf("%s output %d: %v, want %v", g.at, j, got, want)
			}
		}
	}
	t.Logf("integers.tsv radical_inverse_exact: %+v", report)
	if report != (Report{Rows: 602, ErrorRows: 2}) {
		t.Fatal(report)
	}
}

func TestRadicalInverseExactInvalidBase(t *testing.T) {
	for _, base := range []uint32{0, 1} {
		_, _, err := RadicalInverseExact(math.MaxUint64, base)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "base" || invalid.Reason != "must be at least 2" || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("base %d: %v", base, err)
		}
	}
}

func TestVanDerCorputBaseTwo(t *testing.T) {
	for _, n := range radicalSamples {
		a, err := RadicalInverse[float64](n, 2)
		b, err32 := RadicalInverse[float32](n, 2)
		if err != nil || err32 != nil || a != VanDerCorput[float64](n) || b != VanDerCorput[float32](n) || a != UnitFromU64[float64](bits.Reverse64(n)) {
			t.Fatalf("n=%d", n)
		}
	}
}

func TestRadicalInverseFractionForm(t *testing.T) {
	for _, base := range []uint32{2, 3, 7, 10, 7919, math.MaxUint32} {
		for _, n := range radicalSamples {
			num, den, err := RadicalInverseExact(n, base)
			if err != nil {
				t.Fatal(err)
			}
			want := big.NewInt(1)
			for m := n; m > 0; m /= uint64(base) {
				want.Mul(want, new(big.Int).SetUint64(uint64(base)))
			}
			v, err := RadicalInverse[float64](n, base)
			if err != nil || num.Sign() < 0 || num.Cmp(den) >= 0 || den.Cmp(want) != 0 || !inUnitInterval(v) {
				t.Fatalf("n=%d base=%d: %v/%v", n, base, num, den)
			}
		}
	}
}

func TestRadicalInverseStratified(t *testing.T) {
	for _, tc := range []struct {
		base  uint32
		count uint64
	}{{2, 1024}, {3, 729}, {5, 625}, {7919, 7919}} {
		a, b := make([]float64, tc.count), make([]float64, tc.count)
		for n := range tc.count {
			x, err := RadicalInverse[float64](n, tc.base)
			y, err32 := RadicalInverse[float32](n, tc.base)
			if err != nil || err32 != nil {
				t.Fatalf("%v %v", err, err32)
			}
			a[n], b[n] = x, float64(y)
		}
		if !stratified(a, tc.count) || !stratified(b, tc.count) {
			t.Fatalf("base %d", tc.base)
		}
	}
}

func TestUnitFromU64LargestIndex(t *testing.T) {
	if VanDerCorput[float32](math.MaxUint64) != 1-0x1p-24 || VanDerCorput[float64](math.MaxUint64) != 1-0x1p-53 || UnitFromU64[float32](math.MaxUint64-(1<<39)) != 1-0x1p-24 {
		t.Fatal("largest index did not truncate")
	}
	near := float64(uint64(math.MaxUint64)) / 18446744073709552000.0
	if float32(near) != 1 {
		t.Fatal("round to nearest should yield 1")
	}
}
