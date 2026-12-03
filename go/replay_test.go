package qmc

// The fixture reader and the replay helpers, ported from tests/common/mod.rs.
// Each helper collects every failed check and reports them in one t.Errorf that
// starts with "failed rows". The tolerances are those of the Rust helpers.

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-qmc-rust/go/internal/fixture"
)

// table is one fixture file with its name.
type table struct {
	name string
	*fixture.Table
}

// readTable reads tests/fixtures/<base>.tsv (float64) or <base>_f32.tsv (float32).
func readTable[T Float](t testing.TB, base string) table {
	if is32[T]() {
		return readFile(t, base+"_f32.tsv")
	}
	return readFile(t, base+".tsv")
}

// readFile reads tests/fixtures/<name>.
func readFile(t testing.TB, name string) table {
	t.Helper()
	tab, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	return table{name, tab}
}

// col returns the index of a column; the test stops if it is absent.
func (tb table) col(t testing.TB, column string) int {
	t.Helper()
	c := tb.Col(column)
	if c < 0 {
		t.Fatalf("%s: no column %s", tb.name, column)
	}
	return c
}

// num parses a number field (nan, inf, -inf and shortest round-trip decimal text).
func num(t testing.TB, field string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(field, 64)
	if err != nil {
		t.Fatalf("bad number %q: %v", field, err)
	}
	return v
}

// opt parses an optional number field ("-" is none).
func opt(t testing.TB, field string) (float64, bool) {
	t.Helper()
	if field == "-" {
		return 0, false
	}
	return num(t, field), true
}

// intField parses an optional integer field ("-" is none).
func intField(t testing.TB, field string) (uint64, bool) {
	t.Helper()
	if field == "-" {
		return 0, false
	}
	v, err := strconv.ParseUint(field, 10, 64)
	if err != nil {
		t.Fatalf("bad integer %q: %v", field, err)
	}
	return v, true
}

// within is err <= bound (false for NaN): the form of every bound check.
func within(err, bound float64) bool { return err <= bound }

// eps returns the machine epsilon of T as float64.
func eps[T Float]() float64 { return toF64(epsilon[T]()) }

// reporter is the part of testing.TB that finish uses.
type reporter interface {
	Helper()
	Errorf(format string, args ...any)
}

type recorder struct {
	testing.TB
	msg string
}

func (*recorder) Helper() {}
func (r *recorder) Errorf(format string, args ...any) {
	r.msg = fmt.Sprintf(format, args...)
}

// finish reports the failures in one t.Errorf that starts with "failed rows".
func finish(t reporter, file string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d failed rows:\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

// Case holds the arguments of one call of a point or integer function: one
// group of consecutive rows of a fixture file with the same function and arguments.
type Case struct {
	Case      string    // the case id of cases.tsv, or "-"
	N         uint64    // the index (or the first argument)
	Dim       int       // the length of out (the dimension)
	A, B      uint64    // the third and fourth argument, if HasA / HasB
	HasA      bool      // the row has argument a
	HasB      bool      // the row has argument b
	Generator []uint64  // the generating vector of the case, else empty
	Shift     []float64 // the shift of the case, else empty
}

// Report is what a replay did.
type Report struct {
	Rows      int     // fixture rows of the function (one per coordinate, one per error case)
	ErrorRows int     // rows that must give an error
	XRows     int     // rows with a route X value
	Worst     float64 // largest route O error in units of eps*scale (discrepancies only)
}

type group struct {
	c       Case
	at      string
	errCode string
	hasErr  bool
	outputs [][2]string
}

// caseVectors reads cases.tsv: case id to generator and shift.
func caseVectors(t testing.TB) map[string]Case {
	t.Helper()
	tb := readFile(t, "cases.tsv")
	cc, cg, cs := tb.col(t, "case"), tb.col(t, "generator"), tb.col(t, "shift")
	out := map[string]Case{}
	for _, r := range tb.Rows {
		var c Case
		for _, v := range strings.Split(r[cg], ",") {
			u, _ := intField(t, v)
			c.Generator = append(c.Generator, u)
		}
		if r[cs] != "-" {
			for _, v := range strings.Split(r[cs], ",") {
				c.Shift = append(c.Shift, num(t, v))
			}
		}
		out[r[cc]] = c
	}
	return out
}

// groups collects the calls of function: a group starts at a row with j "-" or "0".
func groups(t testing.TB, tb table, function string) []group {
	t.Helper()
	cf, cc, cn, cd := tb.col(t, "function"), tb.col(t, "case"), tb.col(t, "n"), tb.col(t, "dim")
	ca, cb, cj, co, ce := tb.col(t, "a"), tb.col(t, "b"), tb.col(t, "j"), tb.col(t, "o"), tb.col(t, "error")
	cx := tb.Col("x")
	allCases := caseVectors(t)
	var out []group
	for _, r := range tb.Rows {
		if r[cf] != function {
			continue
		}
		if r[cj] == "-" || r[cj] == "0" {
			c := Case{Case: r[cc]}
			if r[cc] != "-" {
				c.Generator, c.Shift = allCases[r[cc]].Generator, allCases[r[cc]].Shift
			}
			c.N, _ = intField(t, r[cn])
			d, err := strconv.Atoi(r[cd])
			if err != nil {
				t.Fatalf("bad dim %q", r[cd])
			}
			c.Dim = d
			c.A, c.HasA = intField(t, r[ca])
			c.B, c.HasB = intField(t, r[cb])
			at := fmt.Sprintf("%s %s case=%s n=%s dim=%s a=%s b=%s", tb.name, function, r[cc], r[cn], r[cd], r[ca], r[cb])
			out = append(out, group{c: c, at: at, errCode: r[ce], hasErr: r[ce] != "-"})
		}
		g := &out[len(out)-1]
		if !g.hasErr {
			if r[cj] != strconv.Itoa(len(g.outputs)) {
				t.Fatalf("%s: j order", g.at)
			}
			x := "-"
			if cx >= 0 {
				x = r[cx]
			}
			g.outputs = append(g.outputs, [2]string{r[co], x})
		}
	}
	if len(out) == 0 {
		t.Fatalf("%s: no rows of %s", tb.name, function)
	}
	return out
}

// errorMatches is true when err is the error that the fixture code names:
// "invalid:<name>" is *InvalidInputError with that name, "length:<name>" is *LengthMismatchError.
func errorMatches(code string, err error) bool {
	kind, name, _ := strings.Cut(code, ":")
	var invalid *InvalidInputError
	var length *LengthMismatchError
	switch {
	case kind == "invalid" && errors.As(err, &invalid):
		return invalid.Name == name
	case kind == "length" && errors.As(err, &length):
		return length.Name == name
	}
	return false
}

// inUnitInterval is route P of every point: 0 <= y < 1 (so not NaN and never 1).
func inUnitInterval(y float64) bool { return y >= 0 && y < 1 }

// replayPointsCore replays every row of function in points.tsv (or points_f32.tsv) through f.
//
//   - Route O: each coordinate equals o bit for bit; the length equals the fixture length.
//   - Route X: where the row has an x, |y - x| <= 2 * eps.
//   - Route P: 0 <= y < 1.
//   - An error row must give that error.
func replayPointsCore[T Float](t testing.TB, function string, f func(*Case) ([]T, error)) (Report, []string) {
	t.Helper()
	tb := readTable[T](t, "points")
	var report Report
	var failures []string
	for _, g := range groups(t, tb, function) {
		got, err := f(&g.c)
		if g.hasErr {
			report.Rows++
			report.ErrorRows++
			if !errorMatches(g.errCode, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v, %v", g.at, g.errCode, got, err))
			}
			continue
		}
		report.Rows += len(g.outputs)
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected a point, got the error %v", g.at, err))
			continue
		}
		if len(got) != len(g.outputs) {
			failures = append(failures, fmt.Sprintf("%s: %d coordinates, fixture %d", g.at, len(got), len(g.outputs)))
			continue
		}
		for j, o := range g.outputs {
			failures = append(failures, checkCoordinate(t, &report, g.at, j, toF64(got[j]), o, 2*eps[T]())...)
		}
	}
	return report, failures
}

func checkCoordinate(t testing.TB, report *Report, at string, j int, y float64, o [2]string, tol float64) []string {
	t.Helper()
	var failures []string
	want := num(t, o[0])
	if math.Float64bits(y) != math.Float64bits(want) {
		failures = append(failures, fmt.Sprintf("%s j=%d: route O: got %e, oracle %e", at, j, y, want))
	}
	if !inUnitInterval(y) {
		failures = append(failures, fmt.Sprintf("%s j=%d: route P: %e is not in [0, 1)", at, j, y))
	}
	if x, ok := opt(t, o[1]); ok {
		report.XRows++
		if !within(math.Abs(y-x), tol) {
			failures = append(failures, fmt.Sprintf("%s j=%d: route X: got %e, x %e", at, j, y, x))
		}
	}
	return failures
}

// replayPoints replays function in points.tsv or points_f32.tsv and reports the failures.
func replayPoints[T Float](t *testing.T, function string, f func(*Case) ([]T, error)) Report {
	t.Helper()
	report, failures := replayPointsCore(t, function, f)
	finish(t, "points", failures)
	t.Logf("points %s: %+v", function, report)
	return report
}

// replayIntegersCore replays every row of function in integers.tsv through f, which
// returns the integer outputs. Route O: each output equals o exactly; an error row must
// give its error.
func replayIntegersCore(t testing.TB, function string, f func(*Case) ([]uint64, error)) (Report, []string) {
	t.Helper()
	tb := readFile(t, "integers.tsv")
	var report Report
	var failures []string
	for _, g := range groups(t, tb, function) {
		got, err := f(&g.c)
		if g.hasErr {
			report.Rows++
			report.ErrorRows++
			if !errorMatches(g.errCode, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v, %v", g.at, g.errCode, got, err))
			}
			continue
		}
		report.Rows += len(g.outputs)
		want := make([]uint64, len(g.outputs))
		for i, o := range g.outputs {
			want[i], _ = intField(t, o[0])
		}
		if err != nil || fmt.Sprint(got) != fmt.Sprint(want) {
			failures = append(failures, fmt.Sprintf("%s: expected %v, got %v, %v", g.at, want, got, err))
		}
	}
	return report, failures
}

// replayIntegers replays function in integers.tsv and reports the failures.
func replayIntegers(t *testing.T, function string, f func(*Case) ([]uint64, error)) Report {
	t.Helper()
	report, failures := replayIntegersCore(t, function, f)
	finish(t, "integers.tsv", failures)
	t.Logf("integers.tsv %s: %+v", function, report)
	return report
}

// pointSet is a point set of sets.tsv: row-major points and their dimension.
type pointSet[T Float] struct {
	Points []T
	Dim    int
}

// pointSets returns the point sets of sets.tsv in the type, by name: the points row
// by row (exact: each value is a float32 value) and the dimension.
func pointSets[T Float](t testing.TB) map[string]pointSet[T] {
	t.Helper()
	tb := readFile(t, "sets.tsv")
	cs, cp := tb.col(t, "set"), tb.col(t, "point")
	out := map[string]pointSet[T]{}
	for _, r := range tb.Rows {
		fields := strings.Split(r[cp], ",")
		e, ok := out[r[cs]]
		if !ok {
			e.Dim = len(fields)
		}
		if e.Dim != len(fields) {
			t.Fatalf("sets.tsv %s: dimension", r[cs])
		}
		for _, v := range fields {
			e.Points = append(e.Points, fromF64[T](num(t, v)))
		}
		out[r[cs]] = e
	}
	return out
}

// reverseOrder returns the points in the reverse order of the points.
func reverseOrder[T Float](points []T, dim int) []T {
	out := make([]T, 0, len(points))
	for i := len(points) - dim; i >= 0; i -= dim {
		out = append(out, points[i:i+dim]...)
	}
	return out
}

// replayDiscrepancyCore replays every row of function in discrepancy.tsv (or _f32)
// through f(points, dim).
//
//   - Route O: |y - o| <= k * eps * scale.
//   - Route X: |y - x| <= k * eps * scale + |x - o| (scipy, float64).
//   - Route P: the result does not change when the points are given in the reverse
//     order (within 2 * k * eps * scale).
//   - Input checks: dim = 0 gives InvalidInput "dim"; an empty slice, a length that is
//     not a multiple of dim, a NaN, -0.5 and 1.5 as a coordinate give InvalidInput "points".
func replayDiscrepancyCore[T Float](t testing.TB, function string, f func([]T, int) (T, error)) (Report, []string) {
	t.Helper()
	tb := readTable[T](t, "discrepancy")
	sets := pointSets[T](t)
	cf, cs, co := tb.col(t, "function"), tb.col(t, "set"), tb.col(t, "o")
	csc, ck, cx := tb.col(t, "scale"), tb.col(t, "k"), tb.col(t, "x")
	var report Report
	var failures []string
	for _, r := range tb.Rows {
		if r[cf] != function {
			continue
		}
		report.Rows++
		at := fmt.Sprintf("%s %s %s", tb.name, function, r[cs])
		set := sets[r[cs]]
		o, scale, k := num(t, r[co]), num(t, r[csc]), num(t, r[ck])
		unit := eps[T]() * scale
		got, err := f(set.Points, set.Dim)
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected %e, got the error %v", at, o, err))
			continue
		}
		y := toF64(got)
		report.Worst = math.Max(report.Worst, math.Abs(y-o)/unit)
		if !within(math.Abs(y-o), k*unit) {
			failures = append(failures, fmt.Sprintf("%s: route O: got %e, oracle %e, error %e eps*scale, k %v", at, y, o, math.Abs(y-o)/unit, k))
		}
		if x, ok := opt(t, r[cx]); ok {
			report.XRows++
			if !within(math.Abs(y-x), k*unit+math.Abs(x-o)) {
				failures = append(failures, fmt.Sprintf("%s: route X: got %e, scipy %e", at, y, x))
			}
		}
		v, err := f(reverseOrder(set.Points, set.Dim), set.Dim)
		if err != nil || !within(math.Abs(toF64(v)-y), 2*k*unit) {
			failures = append(failures, fmt.Sprintf("%s: route P: reverse order gives %v, %v", at, v, err))
		}
	}
	if report.Rows == 0 {
		t.Fatalf("%s: no rows of %s", tb.name, function)
	}
	return report, append(failures, badInputFailures(function, f)...)
}

// badInputFailures checks the input checks of the helper doc.
func badInputFailures[T Float](function string, f func([]T, int) (T, error)) []string {
	half := fromF64[T](0.5)
	bad := []struct {
		points []T
		dim    int
		name   string
	}{
		{[]T{half, half}, 0, "dim"},
		{nil, 2, "points"},
		{[]T{half, half, half}, 2, "points"},
		{[]T{half, fromF64[T](math.NaN())}, 2, "points"},
		{[]T{fromF64[T](-0.5), half}, 2, "points"},
		{[]T{half, fromF64[T](1.5)}, 2, "points"},
	}
	var failures []string
	for _, b := range bad {
		_, err := f(b.points, b.dim)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != b.name {
			failures = append(failures, fmt.Sprintf("%s %v dim=%d: expected InvalidInput %s, got %v", function, b.points, b.dim, b.name, err))
		}
	}
	return failures
}

// replayDiscrepancy replays function in discrepancy.tsv or discrepancy_f32.tsv and
// reports the failures.
func replayDiscrepancy[T Float](t *testing.T, function string, f func([]T, int) (T, error)) Report {
	t.Helper()
	report, failures := replayDiscrepancyCore(t, function, f)
	finish(t, tableName[T]("discrepancy"), failures)
	t.Logf("%s %s: %+v", tableName[T]("discrepancy"), function, report)
	return report
}

func tableName[T Float](base string) string {
	if is32[T]() {
		return base + "_f32.tsv"
	}
	return base + ".tsv"
}

// stratified is route P: the values (in [0, 1)) lie one in each of the count intervals
// [c/count, (c+1)/count). A value at most 1e-6 below a multiple c/count counts in the
// interval that starts there: the truncation of design point Q2 puts an exact multiple
// (for example 1/3) just below it.
func stratified(values []float64, count uint64) bool {
	seen := make([]bool, count)
	n := float64(count)
	if uint64(len(values)) != count {
		return false
	}
	for _, v := range values {
		x := v * n
		up := math.Ceil(x)
		c := math.Floor(x)
		if up-x <= 1e-6*n {
			c = up
		}
		if !inUnitInterval(v) || c >= float64(len(seen)) || seen[int(c)] {
			return false
		}
		seen[int(c)] = true
	}
	return true
}

// isNetBase2 is route P: the points (64-bit fixed-point coordinates, row by row, dim per
// point) are a (t, m, s)-net in base 2 with s = dim and 2^m points: for every split
// d_1 + ... + d_s = m - t, each box of the leading d_j bits of the coordinates holds
// exactly 2^t points.
func isNetBase2(points []uint64, dim int, m, tt uint) bool {
	if tt > m || len(points) != dim<<m {
		return false
	}
	split := make([]uint, dim)
	for {
		var sum uint
		for _, d := range split {
			sum += d
		}
		if sum == m-tt && !boxesBalanced(points, dim, split, m, tt) {
			return false
		}
		i := 0
		for ; i < dim; i++ { // the next split (an odometer with digits 0 ..= m - tt)
			if split[i] < m-tt {
				split[i]++
				break
			}
			split[i] = 0
		}
		if i == dim {
			return true
		}
	}
}

func boxesBalanced(points []uint64, dim int, split []uint, m, tt uint) bool {
	count := map[string]uint64{}
	for i := 0; i+dim <= len(points); i += dim {
		key := make([]string, dim)
		for k, x := range points[i : i+dim] {
			if split[k] != 0 {
				key[k] = strconv.FormatUint(x>>(64-split[k]), 10)
			}
		}
		count[strings.Join(key, ",")]++
	}
	if uint64(len(count)) != 1<<(m-tt) {
		return false
	}
	for _, c := range count {
		if c != 1<<tt {
			return false
		}
	}
	return true
}

func TestReplayGuardRejectsWrongValues(t *testing.T) {
	wrong := func(p []float64, d int) (float64, error) {
		v, err := L2StarDiscrepancySquared(p, d)
		return v * (1 + 1e-6), err
	}
	_, failures := replayDiscrepancyCore(t, "l2_star_discrepancy_squared", wrong)
	if len(failures) == 0 {
		t.Fatal("a result times 1 + 1e-6 passed the replay")
	}
	var rec recorder
	finish(&rec, "discrepancy.tsv", failures)
	if !strings.HasPrefix(rec.msg, "failed rows") {
		t.Fatalf("message %q", rec.msg)
	}
}

func TestReplayHelpersOnPointAndIntegerRows(t *testing.T) {
	points := recorder{TB: t}
	pointReport := replayPoints(&points, "van_der_corput", func(*Case) ([]float64, error) { return []float64{0.5}, nil })
	if !strings.HasPrefix(points.msg, "failed rows") || pointReport.Rows == 0 {
		t.Fatalf("wrong points passed the replay: %+v, %q", pointReport, points.msg)
	}
	integers := recorder{TB: t}
	report := replayIntegers(&integers, "mix64", func(*Case) ([]uint64, error) { return []uint64{1}, nil })
	if !strings.HasPrefix(integers.msg, "failed rows") || report.Rows == 0 {
		t.Fatalf("wrong integers passed the replay: %+v, %q", report, integers.msg)
	}
	if !stratified([]float64{0.1, 0.6}, 2) || stratified([]float64{0.1, 0.2}, 2) || !inUnitInterval(0) || inUnitInterval(1) {
		t.Fatal("route P helpers")
	}
	if !isNetBase2([]uint64{0, 1 << 63}, 1, 1, 0) || isNetBase2([]uint64{0, 0}, 1, 1, 0) {
		t.Fatal("net check")
	}
	if _, ok := opt(t, "-"); ok {
		t.Fatal("opt")
	}
	if got := reverseOrder([]float64{1, 2, 3, 4}, 2); fmt.Sprint(got) != "[3 4 1 2]" {
		t.Fatal(got)
	}
}
