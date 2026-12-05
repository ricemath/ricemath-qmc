package qmc

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

// Rows that need halton_point, sobol_point, lattice_point, van_der_corput or
// hammersley_point are not replayed here: those functions are not in the Go
// package yet. Each replay counts them, and the later row that adds the
// functions adds their sets.

func TestL2StarDiscrepancySquaredReplaysTheFixtures(t *testing.T) {
	r := replayDiscrepancy(t, "l2_star_discrepancy_squared", L2StarDiscrepancySquared[float64])
	r32 := replayDiscrepancy(t, "l2_star_discrepancy_squared", L2StarDiscrepancySquared[float32])
	if r.Rows != 12 || r.XRows != 12 || r32.Rows != 12 || r32.XRows != 12 {
		t.Fatalf("rows %+v %+v", r, r32)
	}
}

func TestCenteredDiscrepancySquaredReplaysTheFixtures(t *testing.T) {
	r := replayDiscrepancy(t, "centered_discrepancy_squared", CenteredDiscrepancySquared[float64])
	r32 := replayDiscrepancy(t, "centered_discrepancy_squared", CenteredDiscrepancySquared[float32])
	if r.Rows != 12 || r.XRows != 12 || r32.Rows != 12 || r32.XRows != 12 {
		t.Fatalf("rows %+v %+v", r, r32)
	}
}

func TestCenteredSquareIsUnchangedByReflectingCoordinate0(t *testing.T) {
	set := pointSets[float64](t)["h64_d5"]
	y, err := CenteredDiscrepancySquared(set.Points, set.Dim)
	if err != nil {
		t.Fatal(err)
	}
	reflected := append([]float64(nil), set.Points...)
	for i := 0; i < len(reflected); i += set.Dim {
		reflected[i] = 1 - reflected[i]
	}
	z, err := CenteredDiscrepancySquared(reflected, set.Dim)
	if err != nil {
		t.Fatal(err)
	}
	if gap := math.Abs(y - z); !(gap <= 1e-13) {
		t.Fatalf("%v vs %v, gap %v", y, z, gap)
	}
}

func TestL2StarSquareOfTheEightMidpointsIsOneOver768(t *testing.T) {
	points := make([]float64, 8)
	for i := range points {
		points[i] = float64(2*i+1) / 16
	}
	y, err := L2StarDiscrepancySquared(points, 1)
	if err != nil {
		t.Fatal(err)
	}
	if gap := math.Abs(y - 1.0/768.0); !(gap <= 1e-15) {
		t.Fatalf("%v gap %v", y, gap)
	}
}

func TestDimZeroAndACoordinateAboveOneAreInvalid(t *testing.T) {
	for _, run := range []func([]float64, int) (float64, error){
		L2StarDiscrepancySquared[float64], CenteredDiscrepancySquared[float64],
		SymmetricDiscrepancySquared[float64], UnanchoredDiscrepancySquared[float64],
	} {
		for _, c := range []struct {
			points []float64
			dim    int
			name   string
		}{{[]float64{0.5}, 0, "dim"}, {[]float64{1.5}, 1, "points"}} {
			_, err := run(c.points, c.dim)
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != c.name || !errors.Is(err, ErrInvalidInput) {
				t.Fatalf("%v dim %d: %v", c.points, c.dim, err)
			}
		}
	}
}

// dataRows returns the data rows of tests/data/<name>: whitespace-separated fields.
func dataRows(t *testing.T, name string) [][]string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + name))
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function") {
			continue
		}
		rows = append(rows, strings.Fields(line))
	}
	return rows
}

// lcgPoints builds the points of a set that needs no point function.
func lcgPoints[T Float](set string, n, dim int) ([]T, bool) {
	p := make([]T, n*dim)
	seed := uint32(42)
	for i := 0; i < n; i++ {
		for k := 0; k < dim; k++ {
			switch set {
			case "uniform":
				seed = seed*1664525 + 1013904223
				p[i*dim+k] = fromU64[T](uint64(seed>>16)) / fromF64[T](65536)
			case "corners":
				p[i*dim+k] = T(i % 2)
			case "one":
				p[i*dim+k] = 1
			case "zero", "equal":
				p[i*dim+k] = 0
				if set == "equal" {
					p[i*dim+k] = 0.5
				}
			default:
				return nil, false
			}
		}
	}
	return p, true
}

func parseNum(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

type weightedRun[T Float] func([]T, int, []T) (T, error)

func weightedErrorRow[T Float](t *testing.T, run weightedRun[T], c []string) {
	t.Helper()
	p := make([]T, mustInt(t, c[5]))
	for i := range p {
		p[i] = fromF64[T](parseNum(t, c[2]))
	}
	w := make([]T, mustInt(t, c[6]))
	for i := range w {
		w[i] = fromF64[T](parseNum(t, c[4]))
	}
	dim := mustInt(t, c[3])
	_, err := run(p, dim, w)
	var length *LengthMismatchError
	var invalid *InvalidInputError
	switch {
	case errors.As(err, &length):
		if length.Name != c[7] || length.Expected != dim || length.Got != len(w) || c[8] != "length" {
			t.Errorf("%v: %v", c, err)
		}
	case errors.As(err, &invalid):
		if invalid.Name != c[7] || c[8] != "invalid" {
			t.Errorf("%v: %v", c, err)
		}
	default:
		t.Errorf("%v: unexpected error %v", c, err)
	}
}

func mustInt(t *testing.T, s string) int {
	t.Helper()
	v, err := strconv.Atoi(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// weightedRow checks one value row of weighted_discrepancy.tsv; it returns false for a skipped set.
func weightedRow[T Float](t *testing.T, c []string, run weightedRun[T]) bool {
	t.Helper()
	dim := mustInt(t, c[3])
	p, ok := lcgPoints[T](c[1], mustInt(t, c[2]), dim)
	if !ok {
		return false
	}
	var w []T
	for _, g := range strings.Split(c[4], ",") {
		w = append(w, fromF64[T](parseNum(t, g)))
	}
	got, err := run(p, dim, w)
	if err != nil {
		t.Errorf("%v: %v", c, err)
		return true
	}
	y := toF64(got)
	o, x, k := parseNum(t, c[5]), parseNum(t, c[6]), parseNum(t, c[7])
	bound := k * eps[T]() * parseNum(t, c[8])
	if !(k >= 16 && math.Abs(y-o) <= bound) {
		t.Errorf("%v: %v", c, y)
	}
	if !(math.Abs(y-x) <= bound+math.Abs(x-o) && y >= -bound) {
		t.Errorf("%v: route X %v", c, y)
	}
	weightedProperties(t, c, p, w, dim, y, bound, run)
	return true
}

func weightedProperties[T Float](t *testing.T, c []string, p, w []T, dim int, y, bound float64, run weightedRun[T]) {
	t.Helper()
	centered := c[0] == "weighted_centered_discrepancy_squared"
	increased := append([]T(nil), w...)
	increased[0]++
	if v, err := run(p, dim, increased); err != nil || !(toF64(v) >= y-4*bound) {
		t.Errorf("%v: monotone in the first weight", c)
	}
	allOne := true
	for _, g := range w {
		allOne = allOne && g == 1
	}
	if allOne && centered {
		if v, err := CenteredDiscrepancySquared(p, dim); err != nil || !(math.Abs(y-toF64(v)) <= 4*bound) {
			t.Errorf("%v: unit weights", c)
		}
	}
	first := make([]T, 0, len(p)/dim)
	for i := 0; i < len(p); i += dim {
		first = append(first, p[i])
	}
	projected := make([]T, dim)
	projected[0] = w[0]
	var d T
	var err error
	if centered {
		d, err = CenteredDiscrepancySquared(first, 1)
	} else {
		d, err = L2StarDiscrepancySquared(first, 1)
	}
	if err != nil {
		t.Fatal(err)
	}
	want := toF64(d) * toF64(w[0])
	tolerance := 256 * eps[T]() * (1 + toF64(w[0]))
	if v, err := run(p, dim, projected); err != nil || !(math.Abs(toF64(v)-want) <= tolerance) {
		t.Errorf("%v: projection", c)
	}
}

func replayWeighted[T Float](t *testing.T, file string) {
	t.Helper()
	var rows, errs, skipped int
	for _, c := range dataRows(t, file) {
		run := weightedRun[T](WeightedL2StarDiscrepancySquared[T])
		if c[0] == "weighted_centered_discrepancy_squared" {
			run = WeightedCenteredDiscrepancySquared[T]
		}
		switch {
		case strings.HasPrefix(c[1], "error_"):
			weightedErrorRow(t, run, c)
			errs++
		case weightedRow(t, c, run):
			rows++
		default:
			skipped++
		}
	}
	t.Logf("%s: %d value rows, %d error rows, %d skipped (halton, sobol)", file, rows, errs, skipped)
	if rows+errs+skipped != 548 || errs != 20 || rows == 0 {
		t.Fatalf("%s: %d, %d, %d", file, rows, errs, skipped)
	}
}

func TestWeightedDiscrepancyReplayF64(t *testing.T) {
	replayWeighted[float64](t, "weighted_discrepancy.tsv")
}

func TestWeightedDiscrepancyReplayF32(t *testing.T) {
	replayWeighted[float32](t, "weighted_discrepancy_f32.tsv")
}

func symmetricErrorRow[T Float](t *testing.T, run func([]T, int) (T, error), name string) {
	t.Helper()
	nan, inf := fromF64[T](math.NaN()), fromF64[T](math.Inf(1))
	cases := map[string]struct {
		p    []T
		dim  int
		name string
	}{
		"dim": {[]T{nan}, 0, "dim"}, "empty": {nil, 1, "points"}, "short": {[]T{0.5}, 2, "points"},
		"odd": {[]T{0.5, 0.5, 0.5}, 2, "points"}, "nan": {[]T{nan}, 1, "points"},
		"low": {[]T{-0.1}, 1, "points"}, "high": {[]T{1.1}, 1, "points"},
		"infinity": {[]T{inf}, 1, "points"}, "negative_infinity": {[]T{-inf}, 1, "points"},
	}
	c, ok := cases[strings.TrimPrefix(name, "error_")]
	if !ok {
		t.Fatalf("unknown error %s", name)
	}
	_, err := run(c.p, c.dim)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != c.name {
		t.Errorf("%s: %v", name, err)
	}
}

func replaySymmetricUnanchored[T Float](t *testing.T, file string) {
	t.Helper()
	var rows, errs, skipped int
	for _, c := range dataRows(t, file) {
		run := SymmetricDiscrepancySquared[T]
		if c[0] == "unanchored_discrepancy_squared" {
			run = UnanchoredDiscrepancySquared[T]
		}
		if strings.HasPrefix(c[1], "error_") {
			symmetricErrorRow(t, run, c[1])
			errs++
			continue
		}
		set, dimText, _ := strings.Cut(c[1], ":")
		dim := mustInt(t, dimText)
		p, ok := lcgPoints[T](set, mustInt(t, c[2]), dim)
		if !ok {
			skipped++
			continue
		}
		y, err := run(p, dim)
		o, k, scale := parseNum(t, c[3]), parseNum(t, c[4]), parseNum(t, c[5])
		bound := k * eps[T]() * scale
		if err != nil || !(math.Abs(toF64(y)-o) <= bound) || !(toF64(y) >= -bound) {
			t.Errorf("%v: %v %v", c, y, err)
		}
		if c[0] == "symmetric_discrepancy_squared" {
			reflected := make([]T, len(p))
			for i, x := range p {
				reflected[i] = 1 - x
			}
			z, err := run(reflected, dim)
			if err != nil {
				t.Fatal(err)
			}
			if !(math.Abs(toF64(y)-toF64(z)) <= 2*bound) {
				t.Errorf("reflection: %v: %v vs %v", c, y, z)
			}
		}
		rows++
	}
	t.Logf("%s: %d value rows, %d error rows, %d skipped (halton, sobol, lattice)", file, rows, errs, skipped)
	if rows+errs+skipped != 308 || errs != 18 || rows == 0 {
		t.Fatalf("%s: %d, %d, %d", file, rows, errs, skipped)
	}
}

func TestSymmetricUnanchoredReplayF64(t *testing.T) {
	replaySymmetricUnanchored[float64](t, "symmetric_unanchored.tsv")
}

func TestSymmetricUnanchoredReplayF32(t *testing.T) {
	replaySymmetricUnanchored[float32](t, "symmetric_unanchored_f32.tsv")
}

func TestUnanchoredSinglePointIsOneTwelfth(t *testing.T) {
	for i := 0; i <= 256; i++ {
		y, err := UnanchoredDiscrepancySquared([]float64{float64(i) / 256}, 1)
		if err != nil || math.Abs(y-1.0/12.0) > 16*eps[float64]() {
			t.Fatalf("%d: %v %v", i, y, err)
		}
		z, err := UnanchoredDiscrepancySquared([]float32{float32(i) / 256}, 1)
		if err != nil || math.Abs(float64(z)-1.0/12.0) > 16*eps[float32]() {
			t.Fatalf("%d: %v %v", i, z, err)
		}
	}
}

func starErrorRow[T Float](t *testing.T, run func([]T, []T) (T, error), dim int, name string) {
	t.Helper()
	p := []T{0.5, 0.5}[:dim]
	switch name {
	case "error_empty":
		p = nil
	case "error_odd":
		p = append(p, 0)
	case "error_nan":
		p[0] = fromF64[T](math.NaN())
	case "error_low":
		p[0] = -0.1
	case "error_high":
		p[0] = 1.1
	case "error_infinity":
		p[0] = fromF64[T](math.Inf(1))
	case "error_work":
	default:
		t.Fatalf("unknown error %s", name)
	}
	work := make([]T, len(p))
	if name == "error_work" {
		work = nil
	}
	_, err := run(p, work)
	var invalid *InvalidInputError
	var length *LengthMismatchError
	ok := errors.As(err, &invalid) && invalid.Name == "points" && name != "error_work"
	ok = ok || errors.As(err, &length) && length.Name == "work" && length.Expected == len(p) && length.Got == 0
	if !ok {
		t.Errorf("%s: %v", name, err)
	}
}

func replayStar[T Float](t *testing.T, file, set string) {
	t.Helper()
	var rows int
	for _, c := range dataRows(t, file) {
		dim := 2
		run := StarDiscrepancy2d[T]
		if strings.HasSuffix(c[0], "1d") {
			dim, run = 1, StarDiscrepancy1d[T]
		}
		if strings.HasPrefix(c[1], "error_") {
			starErrorRow(t, run, dim, c[1])
			continue
		}
		if c[1] != set {
			continue
		}
		p, _ := lcgPoints[T](set, mustInt(t, c[2]), dim)
		work := make([]T, len(p)+1)
		work[len(p)] = 1
		d, err := run(p, work)
		o, k, scale := parseNum(t, c[3]), parseNum(t, c[4]), parseNum(t, c[5])
		bound := k * eps[T]() * scale
		if err != nil || work[len(p)] != 1 || !(math.Abs(toF64(d)-o) <= bound) {
			t.Errorf("%v: %v %v", c, d, err)
		}
		l2, err := L2StarDiscrepancySquared(p, dim)
		if err != nil {
			t.Fatal(err)
		}
		if !(toF64(d)*toF64(d)+bound >= toF64(l2)) {
			t.Errorf("%v: star below the L2 star", c)
		}
		rows++
	}
	if rows == 0 {
		t.Fatalf("%s %s: no rows", file, set)
	}
	t.Logf("%s %s: %d rows", file, set, rows)
}

func TestStarDiscrepancyReplaySetsWithoutPointFunctions(t *testing.T) {
	for _, set := range []string{"equal", "zero"} {
		replayStar[float64](t, "star.tsv", set)
		replayStar[float32](t, "star_f32.tsv", set)
	}
}

func TestStarDiscrepancyKnownValues(t *testing.T) {
	if d, err := StarDiscrepancy1d([]float64{0.25, 0.75}, make([]float64, 2)); err != nil || d != 0.25 {
		t.Fatal(d, err)
	}
	if d, err := StarDiscrepancy2d([]float64{0.5, 0.5}, make([]float64, 2)); err != nil || d != 0.75 {
		t.Fatal(d, err)
	}
	work := []float64{9, 9}
	if _, err := StarDiscrepancy1d([]float64{0.5, 0.5, 0.5}, work); !errors.Is(err, ErrLengthMismatch) || work[0] != 9 {
		t.Fatal(err, work)
	}
}

func TestFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("is32 or epsilon")
	}
	if fromF64[float32](0.1) != float32(0.1) || fromU64[float64](1<<53) != 9007199254740992 || toF64(float32(0.5)) != 0.5 {
		t.Fatal("conversions")
	}
	if !isNaN(math.NaN()) || isFinite(float32(math.Inf(1))) || !isFinite(math.Copysign(0, -1)) {
		t.Fatal("flags")
	}
	if math.Float64bits(abs(math.Copysign(0, -1))) != 0 || abs(float32(-2.5)) != 2.5 {
		t.Fatal("abs")
	}
	if timesPow2Neg(3.0, 1) != 1.5 || timesPow2Neg(1.0, 64) != math.Ldexp(1, -64) ||
		timesPow2Neg(1.0, 1074) != math.SmallestNonzeroFloat64 ||
		timesPow2Neg(float32(1), 149) != math.SmallestNonzeroFloat32 ||
		timesPow2Neg(float32(5), 130) != math.Float32frombits(5<<19) || timesPow2Neg(7.0, 0) != 7 {
		t.Fatal("timesPow2Neg")
	}
}

func TestCheckOutLen(t *testing.T) {
	var invalid *InvalidInputError
	if checkOutLen(1, 1000) != nil || checkOutLen(1000, 1000) != nil ||
		!errors.As(checkOutLen(0, 1000), &invalid) || invalid.Name != "out" || checkOutLen(1001, 1000) == nil {
		t.Fatal(fmt.Sprint("checkOutLen ", checkOutLen(0, 1000)))
	}
	if checkOutLen(2, 2) != nil || checkOutLen(3, 2) == nil {
		t.Fatal("checkOutLen must use the caller's maximum dimension")
	}
}
