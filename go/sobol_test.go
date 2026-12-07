package qmc

import (
	"math"
	"testing"
)

func requireSobolOK(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestSobolPointU64ReplaysTheFixtures(t *testing.T) {
	r := replayIntegers(t, "sobol_point_u64", func(c *Case) ([]uint64, error) {
		out := make([]uint64, c.Dim)
		return out, SobolPointU64(c.N, out)
	})
	if r.Rows != 3242 || r.ErrorRows != 2 {
		t.Fatal(r)
	}
}

func TestSobolPointReplaysTheFixtures(t *testing.T) {
	sobolPointRows[float64](t)
	sobolPointRows[float32](t)
}

func sobolPointRows[T Float](t *testing.T) {
	r := replayPoints[T](t, "sobol_point", func(c *Case) ([]T, error) {
		out := make([]T, c.Dim)
		return out, SobolPoint(c.N, out)
	})
	if r.Rows != 3242 || r.ErrorRows != 2 {
		t.Fatal(r)
	}
}

func TestInterlacedSobolPointFilesMatchBitForBit(t *testing.T) {
	interlacedRows[float64](t)
	interlacedRows[float32](t)
}

func interlacedRows[T Float](t *testing.T) {
	tb := dataTable[T](t, "interlaced")
	report := Report{}
	gs := groups(t, tb, "interlaced_sobol_point")
	for i := range gs {
		g := &gs[i]
		out := make([]T, g.c.Dim)
		for j := range out {
			out[j] = 7
		}
		err := InterlacedSobolPoint(g.c.N, interlacedFixtureAlpha(t, g.c.A), out)
		checkDataGroup(t, &report, g, out, err)
	}
	if report.Rows != 4321 || report.ErrorRows != 9 {
		t.Fatal(report)
	}
	t.Logf("%s floats: %+v", tb.name, report)
	if is32[T]() {
		return
	}
	interlacedU64Rows(t, tb)
}

func interlacedU64Rows(t *testing.T, tb table) {
	report := Report{}
	gs := groups(t, tb, "interlaced_sobol_point_u64")
	for i := range gs {
		g := &gs[i]
		out := make([]uint64, g.c.Dim)
		for j := range out {
			out[j] = 7
		}
		err := InterlacedSobolPointU64(g.c.N, interlacedFixtureAlpha(t, g.c.A), out)
		if g.hasErr {
			report.Rows++
			report.ErrorRows++
			if !errorMatches(g.errCode, err) {
				t.Fatal(g.at, err)
			}
			for _, v := range out {
				if v != 7 {
					t.Fatal("changed output")
				}
			}
			continue
		}
		requireSobolOK(t, err)
		for j, o := range g.outputs {
			for _, value := range o {
				want, _ := intField(t, value)
				if out[j] != want {
					t.Fatalf("%s j=%d got %d want %d", g.at, j, out[j], want)
				}
			}
			report.Rows++
			report.XRows++
		}
	}
	if report.Rows != 4321 || report.ErrorRows != 9 {
		t.Fatal(report)
	}
	t.Logf("%s integers: %+v", tb.name, report)
}

func TestSobolPointCoordinateZeroAndFixedPointConversion(t *testing.T) {
	for _, n := range []uint64{0, 1, 2, 3, 7, 12345, ^uint64(0)} {
		var fixed [7]uint64
		var wide [7]float64
		var narrow [7]float32
		requireSobolOK(t, SobolPointU64(n, fixed[:]))
		requireSobolOK(t, SobolPoint(n, wide[:]))
		requireSobolOK(t, SobolPoint(n, narrow[:]))
		if wide[0] != VanDerCorput[float64](n) {
			t.Fatal(n, wide[0])
		}
		for j, x := range fixed {
			if wide[j] != UnitFromU64[float64](x) || narrow[j] != UnitFromU64[float32](x) {
				t.Fatal(n, j)
			}
		}
	}
}

func TestInterlacedSobolPointAlphaOneIsTheSobolPoint(t *testing.T) {
	for _, n := range []uint64{0, 1, 2, 3, 255, 256, 12345, 1 << 53, ^uint64(0) - 1, ^uint64(0)} {
		var plain, interlaced [MaxDimension]uint64
		requireSobolOK(t, SobolPointU64(n, plain[:]))
		requireSobolOK(t, InterlacedSobolPointU64(n, 1, interlaced[:]))
		if plain != interlaced {
			t.Fatal(n)
		}
	}
}

func TestInterlacedSobolPointU64BitPlacement(t *testing.T) {
	for alpha := 1; alpha <= 4; alpha++ {
		for _, n := range []uint64{1, 6, 12345, 1 << 40, ^uint64(0)} {
			var plain [20]uint64
			var out [5]uint64
			requireSobolOK(t, SobolPointU64(n, plain[:5*alpha]))
			requireSobolOK(t, InterlacedSobolPointU64(n, uint32(alpha), out[:]))
			for j, y := range out {
				for position := 0; position < 64; position++ {
					component := plain[j*alpha+position%alpha]
					bit := (component >> (63 - position/alpha)) & 1
					if (y>>(63-position))&1 != bit {
						t.Fatal(n, alpha, j, position)
					}
				}
			}
		}
	}
}

func TestInterlacedSobolPointU64AlphaTwoStratifiesCoordinateZero(t *testing.T) {
	for m := 1; m <= 4; m++ {
		count := 1 << (2 * m)
		cells := make([]bool, count)
		for n := 0; n < count; n++ {
			var out [1]uint64
			requireSobolOK(t, InterlacedSobolPointU64(uint64(n), 2, out[:]))
			cell := out[0] >> (64 - 2*m)
			if cells[cell] {
				t.Fatal(m, n, cell)
			}
			cells[cell] = true
		}
	}
}

func TestInterlacedSobolPointUnitIntervalAndMaximumDimensions(t *testing.T) {
	for alpha := uint32(1); alpha <= 4; alpha++ {
		for _, n := range []uint64{0, 1, 1000, ^uint64(0)} {
			dim := MaxDimension / int(alpha)
			fixed, wide, narrow := make([]uint64, dim), make([]float64, dim), make([]float32, dim)
			requireSobolOK(t, InterlacedSobolPointU64(n, alpha, fixed))
			requireSobolOK(t, InterlacedSobolPoint(n, alpha, wide))
			requireSobolOK(t, InterlacedSobolPoint(n, alpha, narrow))
			for j, v := range fixed {
				if !inUnitInterval(wide[j]) || !inUnitInterval(float64(narrow[j])) ||
					wide[j] != UnitFromU64[float64](v) || narrow[j] != UnitFromU64[float32](v) {
					t.Fatal(alpha, n, j)
				}
			}
		}
	}
}

func TestSobolPointBadDimensionAndInterlacedSobolPointValidationOrder(t *testing.T) {
	for _, alpha := range []uint32{0, 1, 2, 3, 4, 5, math.MaxUint32} {
		limit := MaxDimension
		if alpha >= 1 && alpha <= 4 {
			limit /= int(alpha)
		}
		for _, dim := range []int{0, limit + 1, 1001} {
			checkInterlacedErrors[float64](t, alpha, dim)
			checkInterlacedErrors[float32](t, alpha, dim)
		}
	}
	for _, dim := range []int{0, 1001} {
		fixed := make([]uint64, dim)
		wide, narrow := make([]float64, dim), make([]float32, dim)
		for j := range fixed {
			fixed[j], wide[j], narrow[j] = 7, 7, 7
		}
		for _, err := range []error{SobolPointU64(3, fixed), SobolPoint(3, wide), SobolPoint(3, narrow)} {
			if !errorMatches("invalid:out", err) {
				t.Fatal(err)
			}
		}
		for j := range fixed {
			if fixed[j] != 7 || wide[j] != 7 || narrow[j] != 7 {
				t.Fatal("changed output")
			}
		}
	}
}

func checkInterlacedErrors[T Float](t *testing.T, alpha uint32, dim int) {
	fixed, unit := make([]uint64, dim), make([]T, dim)
	for j := range fixed {
		fixed[j], unit[j] = 7, 7
	}
	code := "invalid:out"
	if alpha == 0 || alpha > 4 {
		code = "invalid:alpha"
	}
	for _, err := range []error{InterlacedSobolPointU64(0, alpha, fixed), InterlacedSobolPoint(0, alpha, unit)} {
		if !errorMatches(code, err) {
			t.Fatal(alpha, dim, err)
		}
	}
	for j := range fixed {
		if fixed[j] != 7 || unit[j] != 7 {
			t.Fatal("changed output")
		}
	}
}

func TestSobolPointTheFirstPointsAreANet(t *testing.T) {
	for _, c := range []struct {
		s int
		t uint
	}{{2, 0}, {3, 1}, {4, 3}} {
		for m := c.t; m <= 10; m++ {
			points := make([][4]uint64, 1<<m)
			for n := range points {
				requireSobolOK(t, SobolPointU64(uint64(n), points[n][:c.s]))
			}
			sobolNetDepths(t, points, c.s, m-c.t, 0, [4]uint{}, 1<<c.t)
		}
	}
}

func sobolNetDepths(t *testing.T, points [][4]uint64, dim int, remaining uint, j int, depths [4]uint, per int) {
	if j < dim-1 {
		for d := uint(0); d <= remaining; d++ {
			depths[j] = d
			sobolNetDepths(t, points, dim, remaining-d, j+1, depths, per)
		}
		return
	}
	depths[j] = remaining
	cells := make(map[uint64]int)
	for _, p := range points {
		var cell uint64
		for k, d := range depths {
			cell <<= d
			if d != 0 {
				cell |= p[k] >> (64 - d)
			}
		}
		cells[cell]++
	}
	if len(cells)*per != len(points) {
		t.Fatal("missing net cells", depths)
	}
	for _, count := range cells {
		if count != per {
			t.Fatal("net occupancy", depths, count)
		}
	}
}

func interlacedFixtureAlpha(t *testing.T, value uint64) uint32 {
	t.Helper()
	if value > math.MaxUint32 {
		t.Fatal("alpha does not fit uint32", value)
		return 0
	}
	return uint32(value)
}
