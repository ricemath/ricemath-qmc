package qmc

import (
	"github.com/ricemath/ricemath-qmc-rust/go/internal/fixture"
	"testing"
)

func TestScrambledHaltonPointFixtures(t *testing.T) {
	permutedPointRows[float64](t)
	permutedPointRows[float32](t)
}

func permutedPointRows[T Float](t *testing.T) {
	t.Helper()
	rows := 0
	for _, name := range []string{"scrambled_radical_inverse", "scrambled_halton_point", "leaped_halton_point"} {
		r := replayPoints[T](t, name, func(c *Case) ([]T, error) {
			out := make([]T, c.Dim)
			var err error
			switch name {
			case "scrambled_radical_inverse":
				out[0], err = ScrambledRadicalInverse[T](c.N, uint32(c.A), c.B)
			case "scrambled_halton_point":
				err = ScrambledHaltonPoint(c.N, c.B, out)
			case "leaped_halton_point":
				err = LeapedHaltonPoint(c.N, c.A, out)
			}
			return out, err
		})
		rows += r.Rows
	}
	if rows != 1838 {
		t.Fatalf("rows: %d", rows)
	}
}

func dataTable[T Float](t *testing.T, name string) table {
	t.Helper()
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
	t.Helper()
	tb := dataTable[T](t, "permuted_halton")
	report := Report{}
	for _, name := range []string{"permuted_radical_inverse", "permuted_halton_point"} {
		for _, g := range groups(t, tb, name) {
			out := make([]T, g.c.Dim)
			for j := range out {
				out[j] = 7
			}
			var err error
			if name == "permuted_radical_inverse" {
				var value T
				value, err = PermutedRadicalInverse[T](g.c.N, uint32(g.c.A), g.c.B)
				if err == nil {
					out[0] = value
				}
			} else {
				err = PermutedHaltonPoint(g.c.N, g.c.B, out)
			}
			checkDataGroup(t, &report, g, out, err)
		}
	}
	if report.Rows != 5045 || report.ErrorRows != 8 {
		t.Fatalf("report: %+v", report)
	}
	t.Logf("%s: %+v", tb.name, report)
}

func checkDataGroup[T Float](t *testing.T, report *Report, g group, out []T, err error) {
	t.Helper()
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
