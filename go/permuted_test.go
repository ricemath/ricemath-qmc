package qmc

import (
	"slices"
	"testing"

	"github.com/ricemath/ricemath-qmc-rust/go/internal/fixture"
)

func TestScrambledHaltonPointFixtures(t *testing.T) {
	permutedPointRows[float64](t)
	permutedPointRows[float32](t)
}

func permutedPointRows[T Float](t *testing.T) {
	rows := 0
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{
		{"scrambled_radical_inverse", 364, 4}, {"scrambled_halton_point", 1282, 2}, {"leaped_halton_point", 192, 3},
	} {
		name := tc.name
		r := replayPoints[T](t, name, func(c *Case) ([]T, error) {
			out := make([]T, c.Dim)
			var err error
			switch name {
			case "scrambled_radical_inverse":
				out[0], err = ScrambledRadicalInverse[T](c.N, permutedFixtureBase(t, c.A), c.B)
			case "scrambled_halton_point":
				err = ScrambledHaltonPoint(c.N, c.B, out)
			case "leaped_halton_point":
				err = LeapedHaltonPoint(c.N, c.A, out)
			}
			return out, err
		})
		if r.Rows != tc.rows || r.ErrorRows != tc.errors {
			t.Fatalf("%s: %+v", name, r)
		}
		rows += r.Rows
	}
	if rows != 1838 {
		t.Fatalf("rows: %d", rows)
	}
}

func dataTable[T Float](t *testing.T, name string) table {
	if is32[T]() {
		name += "_f32"
	}
	tab, err := fixture.Read("../tests/data/" + name + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return table{name, tab}
}

func TestPermutedHaltonPointFixtures(t *testing.T) {
	permutedDataRows[float64](t)
	permutedDataRows[float32](t)
}

func permutedDataRows[T Float](t *testing.T) {
	tb := dataTable[T](t, "permuted_halton")
	report := Report{}
	for _, name := range []string{"permuted_radical_inverse", "permuted_halton_point"} {
		gs := groups(t, tb, name)
		for i := range gs {
			g := &gs[i]
			out := make([]T, g.c.Dim)
			for j := range out {
				out[j] = 7
			}
			var err error
			if name == "permuted_radical_inverse" {
				var value T
				value, err = PermutedRadicalInverse[T](g.c.N, permutedFixtureBase(t, g.c.A), g.c.B)
				if err == nil {
					out[0] = value
				}
			} else {
				err = PermutedHaltonPoint(g.c.N, g.c.B, out)
			}
			checkDataGroup(t, &report, g, out, err)
			for j, o := range g.outputs {
				if out[j] != T(num(t, o[1])) {
					t.Fatalf("%s j=%d: route X is not bit exact", g.at, j)
				}
			}
		}
	}
	if report.Rows != 5045 || report.ErrorRows != 8 {
		t.Fatalf("report: %+v", report)
	}
	t.Logf("%s: %+v", tb.name, report)
}

func checkDataGroup[T Float](t *testing.T, report *Report, g *group, out []T, err error) {
	if g.hasErr {
		report.Rows++
		report.ErrorRows++
		if !errorMatches(g.errCode, err) {
			t.Fatalf("%s: %v", g.at, err)
		}
		for _, v := range out {
			if v != 7 {
				t.Fatalf("%s changed output", g.at)
			}
		}
		return
	}
	if err != nil {
		t.Fatalf("%s: %v", g.at, err)
	}
	for j, o := range g.outputs {
		report.Rows++
		failures := checkCoordinate(t, report, g.at, j, float64(out[j]), o, 2*eps[T]())
		if len(failures) > 0 {
			t.Fatal(failures)
		}
	}
}

func TestScrambledRadicalInverseStratificationAndSeeds(t *testing.T) {
	for _, c := range []struct {
		base uint32
		seed uint64
	}{{3, 99}, {5, 7}} {
		count := uint64(c.base) * uint64(c.base) * uint64(c.base) * uint64(c.base) * uint64(c.base)
		cells := make([]bool, count)
		for n := uint64(0); n < count; n++ {
			v, err := ScrambledRadicalInverse[float64](n, c.base, c.seed)
			if err != nil {
				t.Fatal(err)
			}
			cell := int(v * float64(count))
			if cell < 0 || cell >= len(cells) || cells[cell] {
				t.Fatalf("base=%d n=%d cell=%d", c.base, n, cell)
			}
			cells[cell] = true
		}
	}
	a, err := ScrambledRadicalInverse[float64](5, 3, 1)
	if err != nil {
		t.Fatal(err)
	}
	b, err := ScrambledRadicalInverse[float64](5, 3, 2)
	if err != nil || a == b {
		t.Fatalf("seeds: %v %v %v", a, b, err)
	}
}

func TestLeapedHaltonPointProductAndErrors(t *testing.T) {
	for _, n := range []uint64{0, 1, 2, 100, 12345} {
		for _, leap := range []uint64{1, 409} {
			var got, want [5]float64
			if err := LeapedHaltonPoint(n, leap, got[:]); err != nil {
				t.Fatal(err)
			}
			if err := HaltonPoint(n*leap, want[:]); err != nil {
				t.Fatal(err)
			}
			if got != want {
				t.Fatalf("n=%d leap=%d", n, leap)
			}
		}
	}
	for _, c := range []struct {
		n, leap uint64
		dim     int
		name    string
	}{
		{5, 0, 4, "leap"}, {1, 0, 0, "out"}, {1, 0, 1001, "out"}, {1 << 63, 409, 4, "n"},
	} {
		out := make([]float64, c.dim)
		for j := range out {
			out[j] = 0.25
		}
		if err := LeapedHaltonPoint(c.n, c.leap, out); !errorMatches("invalid:"+c.name, err) {
			t.Fatalf("%+v: %v", c, err)
		}
		for _, v := range out {
			if v != 0.25 {
				t.Fatal("output changed")
			}
		}
	}
}

func TestPermutedHaltonPointLeadingZerosAndDimensionSeeds(t *testing.T) {
	value, err := PermutedRadicalInverse[float64](0, 2, 0)
	if err != nil || value == 0 || !inUnitInterval(value) {
		t.Fatalf("leading zeros: %v %v", value, err)
	}
	for _, n := range []uint64{0, 1, 1<<32 + 1, ^uint64(0)} {
		var out [54]float64
		if err := PermutedHaltonPoint(n, 1<<63, out[:]); err != nil {
			t.Fatal(err)
		}
		for j, base := range haltonPrimes[:54] {
			want, err := PermutedRadicalInverse[float64](n, base, DimensionSeed(1<<63, j))
			if err != nil || out[j] != want || !inUnitInterval(out[j]) {
				t.Fatalf("n=%d j=%d: %v", n, j, err)
			}
		}
	}
}

func TestPermutedRadicalInverseEveryDigitPositionIsBijection(t *testing.T) {
	for _, base := range haltonPrimes[:54] {
		for _, seed := range []uint64{0, 1, 1 << 63} {
			den := u128{0, 1}
			for pos := uint64(0); den.hi == 0; pos++ {
				table := digitPermutation(base, seed, pos)
				digits := table[:base]
				slices.Sort(digits)
				for j, v := range digits {
					if int(v) != j {
						t.Fatalf("base=%d seed=%d pos=%d", base, seed, pos)
					}
				}
				den = radicalMul(den, uint64(base))
			}
		}
	}
}

func permutedFixtureBase(t *testing.T, n uint64) uint32 {
	if n > 1<<32-1 {
		t.Fatalf("base outside uint32: %d", n)
		return 0
	}
	return uint32(n)
}
