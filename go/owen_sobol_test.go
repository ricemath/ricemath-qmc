package qmc

import "testing"

func TestOwenSobolPointFixtures(t *testing.T) {
	owenPointRows[float64](t)
	owenPointRows[float32](t)
}

func owenPointRows[T Float](t *testing.T) {
	t.Helper()
	r := replayPoints[T](t, "owen_sobol_point", func(c *Case) ([]T, error) {
		out := make([]T, c.Dim)
		return out, OwenSobolPoint(c.N, c.B, out)
	})
	if r.Rows != 1142 || r.ErrorRows != 2 {
		t.Fatalf("report: %+v", r)
	}
}

func TestDigitalShiftSobolPointLmsSobolPointFixtures(t *testing.T) {
	lmsDataRows[float64](t)
	lmsDataRows[float32](t)
}

func lmsDataRows[T Float](t *testing.T) {
	t.Helper()
	tb := dataTable[T](t, "lms_sobol")
	report := Report{}
	names := []string{"digital_shift_sobol_point", "lms_sobol_point"}
	if !is32[T]() {
		names = append(names, "lms_sobol_point_u64")
	}
	for _, name := range names {
		for _, g := range groups(t, tb, name) {
			if name == "lms_sobol_point_u64" {
				checkLmsIntegers(t, &report, g)
				continue
			}
			out := make([]T, g.c.Dim)
			for j := range out {
				out[j] = 7
			}
			var err error
			if name == "lms_sobol_point" {
				err = LmsSobolPoint(g.c.N, g.c.A, out)
			} else {
				err = DigitalShiftSobolPoint(g.c.N, g.c.A, out)
			}
			checkDataGroup(t, &report, g, out, err)
		}
	}
	want, errors := 9711, 9
	if is32[T]() {
		want, errors = 6474, 6
	}
	if report.Rows != want || report.ErrorRows != errors {
		t.Fatalf("report: %+v", report)
	}
	t.Logf("%s: %+v", tb.name, report)
}

func checkLmsIntegers(t *testing.T, report *Report, g group) {
	t.Helper()
	out := make([]uint64, g.c.Dim)
	for j := range out {
		out[j] = 7
	}
	err := LmsSobolPointU64(g.c.N, g.c.A, out)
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
		t.Fatal(err)
	}
	for j, o := range g.outputs {
		report.Rows++
		for _, value := range o {
			want, _ := intField(t, value)
			if out[j] != want {
				t.Fatalf("%s j=%d got %d want %d", g.at, j, out[j], want)
			}
		}
		report.XRows++
	}
}

func TestOwenSobolPointDimensionSeedsAndDifferentSeeds(t *testing.T) {
	for _, n := range []uint64{0, 1, 2, 77, 1023, 1 << 40, ^uint64(0)} {
		for _, seed := range []uint64{0, 5, ^uint64(0)} {
			var wide [6]float64
			var narrow [6]float32
			if err := OwenSobolPoint(n, seed, wide[:]); err != nil {
				t.Fatal(err)
			}
			if err := OwenSobolPoint(n, seed, narrow[:]); err != nil {
				t.Fatal(err)
			}
			for j := range wide {
				x := scrambledSobolCoordinate(n, j)
				y := OwenScrambleU64(x, DimensionSeed(seed, j))
				if wide[j] != unitFromFixed[float64](y) || narrow[j] != unitFromFixed[float32](y) {
					t.Fatalf("n=%d seed=%d j=%d", n, seed, j)
				}
			}
		}
		var a, b [4]float64
		if err := OwenSobolPoint(n, 1, a[:]); err != nil {
			t.Fatal(err)
		}
		if err := OwenSobolPoint(n, 2, b[:]); err != nil {
			t.Fatal(err)
		}
		if a == b {
			t.Fatalf("same points n=%d", n)
		}
	}
}

func TestLmsSobolPointU64OwenSobolPointOutputValidation(t *testing.T) {
	checkSobolOutputValidation[float64](t)
	checkSobolOutputValidation[float32](t)
	for _, dim := range []int{0, 1001, 2000} {
		out := make([]uint64, dim)
		for j := range out {
			out[j] = 7
		}
		if err := LmsSobolPointU64(3, 1, out); !errorMatches("invalid:out", err) {
			t.Fatal(err)
		}
		for _, v := range out {
			if v != 7 {
				t.Fatal("changed integer output")
			}
		}
	}
}

func checkSobolOutputValidation[T Float](t *testing.T) {
	t.Helper()
	for _, dim := range []int{0, 1001, 2000, 1000} {
		for _, f := range []func(uint64, uint64, []T) error{OwenSobolPoint[T], DigitalShiftSobolPoint[T], LmsSobolPoint[T]} {
			out := make([]T, dim)
			for j := range out {
				out[j] = 7
			}
			err := f(^uint64(0), ^uint64(0), out)
			if dim == 1000 {
				if err != nil {
					t.Fatal(err)
				}
				for _, v := range out {
					if !inUnitInterval(float64(v)) {
						t.Fatal(v)
					}
				}
			} else {
				if !errorMatches("invalid:out", err) {
					t.Fatal(err)
				}
				for _, v := range out {
					if v != 7 {
						t.Fatal("changed float output")
					}
				}
			}
		}
	}
}

// Net boxes use top bits only; float truncation preserves these at m <= 10.
func sobolBoxesHold(points [][3]uint64, depths [3]uint, per int) bool {
	cells := make([]int, 1<<(depths[0]+depths[1]+depths[2]))
	for _, p := range points {
		cell := uint64(0)
		for j, d := range depths {
			cell <<= d
			if d > 0 {
				cell |= p[j] >> (64 - d)
			}
		}
		cells[cell]++
	}
	for _, count := range cells {
		if count != per {
			return false
		}
	}
	return true
}

func TestOwenSobolPointScramblingKeepsNetProperty(t *testing.T) {
	for m := uint(1); m <= 10; m++ {
		points := make([][3]uint64, 1<<m)
		for n := range points {
			var out [3]float64
			if err := OwenSobolPoint(uint64(n), 5, out[:]); err != nil {
				t.Fatal(err)
			}
			for j, v := range out {
				points[n][j] = uint64(v * 0x1p64)
			}
		}
		for a := uint(0); a < m; a++ {
			for b := uint(0); b < m-a; b++ {
				if !sobolBoxesHold(points, [3]uint{a, b, m - 1 - a - b}, 2) {
					t.Fatalf("m=%d a=%d b=%d", m, a, b)
				}
			}
		}
	}
}

func TestDigitalShiftSobolPointLmsSobolPointStratificationAndNet(t *testing.T) {
	for _, seed := range []uint64{0, 1, 987654321} {
		for m := uint(1); m <= 10; m++ {
			sets := [3][][3]uint64{}
			for k := range sets {
				sets[k] = make([][3]uint64, 1<<m)
			}
			for n := range sets[0] {
				var fixed [2]uint64
				var shifted, linear [2]float64
				if err := LmsSobolPointU64(uint64(n), seed, fixed[:]); err != nil {
					t.Fatal(err)
				}
				if err := DigitalShiftSobolPoint(uint64(n), seed, shifted[:]); err != nil {
					t.Fatal(err)
				}
				if err := LmsSobolPoint(uint64(n), seed, linear[:]); err != nil {
					t.Fatal(err)
				}
				for j := range fixed {
					sets[0][n][j] = scrambledSobolCoordinate(uint64(n), j)
					sets[1][n][j] = uint64(shifted[j] * 0x1p64)
					sets[2][n][j] = fixed[j]
					if !inUnitInterval(linear[j]) || !inUnitInterval(shifted[j]) {
						t.Fatal("outside unit interval")
					}
				}
			}
			for k := range sets {
				for a := uint(0); a <= m; a++ {
					if !sobolBoxesHold(sets[k], [3]uint{a, m - a, 0}, 1) {
						t.Fatalf("seed=%d m=%d set=%d a=%d", seed, m, k, a)
					}
				}
			}
		}
	}
}
