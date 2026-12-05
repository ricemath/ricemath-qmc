package qmc

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
)

// dataRowsOf reads tests/data/<name>: the data rows (split at tabs, header and
// comments dropped) and the row count declared in the comment header.
func dataRowsOf[T Float](t *testing.T, base string) ([][]string, int) {
	t.Helper()
	name := base + ".tsv"
	if is32[T]() {
		name = base + "_f32.tsv"
	}
	raw, err := fs.ReadFile(os.DirFS("../tests/data"), name)
	if err != nil {
		t.Fatal(err)
	}
	declared := -1
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSuffix(string(raw), "\n"), "\n") {
		switch {
		case strings.HasPrefix(line, "#"):
			if _, tail, ok := strings.Cut(line, "rows "); ok && declared < 0 {
				declared, err = strconv.Atoi(tail)
				if err != nil {
					t.Fatal(err)
				}
			}
		case !strings.HasPrefix(line, "function"):
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows, declared
}

func parseU64s[T Float](t *testing.T, field string) []uint64 {
	t.Helper()
	var out []uint64
	for _, s := range strings.Split(field, ",") {
		if s == "" || s == "-" {
			continue
		}
		v, err := strconv.ParseUint(s, 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func parseWeights[T Float](t *testing.T, field string) []T {
	t.Helper()
	var out []T
	for _, s := range strings.Split(field, ",") {
		if s != "" {
			out = append(out, fromF64[T](num(t, s)))
		}
	}
	return out
}

// bound is the row tolerance k * eps * scale.
func bound[T Float](t *testing.T, k, scale string) float64 {
	return num(t, k) * eps[T]() * num(t, scale)
}

func both(t *testing.T, name string, f64, f32 func(*testing.T)) {
	t.Run(name+"/f64", f64)
	t.Run(name+"/f32", f32)
}

func latticeRows[T Float](t *testing.T) Report {
	return replayPoints(t, "lattice_point", func(c *Case) ([]T, error) {
		out := make([]T, c.Dim)
		return out, LatticePoint(c.N, c.A, c.Generator, out)
	})
}

func shiftedRows[T Float](t *testing.T) Report {
	return replayPoints(t, "shifted_lattice_point", func(c *Case) ([]T, error) {
		out := make([]T, c.Dim)
		shift := make([]T, len(c.Shift))
		for i, s := range c.Shift {
			shift[i] = fromF64[T](s)
		}
		return out, ShiftedLatticePoint(c.N, c.A, c.Generator, shift, out)
	})
}

func TestLatticePointReplaysTheFixtures(t *testing.T) {
	for _, r := range []Report{latticeRows[float64](t), latticeRows[float32](t)} {
		if r.Rows != 124 || r.ErrorRows != 2 {
			t.Fatalf("report %+v", r)
		}
	}
}

func TestShiftedLatticePointReplaysTheFixtures(t *testing.T) {
	for _, r := range []Report{shiftedRows[float64](t), shiftedRows[float32](t)} {
		if r.Rows != 90 || r.ErrorRows != 3 {
			t.Fatalf("report %+v", r)
		}
	}
}

func TestKorobovGeneratorReplaysTheFixtures(t *testing.T) {
	r := replayIntegers(t, "korobov_generator", func(c *Case) ([]uint64, error) {
		out := make([]uint64, c.Dim)
		return out, KorobovGenerator(c.A, c.B, out)
	})
	if r.Rows != 24 || r.ErrorRows != 1 {
		t.Fatalf("report %+v", r)
	}
}

func TestLatticePointErrorsNameTheRustInputs(t *testing.T) {
	var in *InvalidInputError
	var ln *LengthMismatchError
	if err := LatticePoint(3, 0, []uint64{1}, make([]float64, 1)); !errors.As(err, &in) || in.Name != "n_points" {
		t.Fatal(err)
	}
	if err := LatticePoint(3, 5, nil, []float64{}); !errors.As(err, &in) || in.Name != "out" {
		t.Fatal(err)
	}
	if err := LatticePoint(3, 5, []uint64{1}, make([]float32, 2)); !errors.As(err, &ln) || ln.Name != "generator" || ln.Expected != 2 || ln.Got != 1 {
		t.Fatal(err)
	}
}

func TestTheFibonacciRuleIsStratified(t *testing.T) {
	column := func(coord int, is64 bool) []float64 {
		var out []float64
		for n := range uint64(89) {
			if is64 {
				p := make([]float64, 2)
				if err := LatticePoint(n, 89, []uint64{1, 55}, p); err != nil {
					t.Fatal(err)
				}
				out = append(out, p[coord])
			} else {
				p := make([]float32, 2)
				if err := LatticePoint(n, 89, []uint64{1, 55}, p); err != nil {
					t.Fatal(err)
				}
				out = append(out, float64(p[coord]))
			}
		}
		return out
	}
	for _, is64 := range []bool{true, false} {
		for coord := range 2 {
			if !stratified(column(coord, is64), 89) {
				t.Fatalf("coordinate %d, float64 %v", coord, is64)
			}
		}
	}
}

func TestKorobovStepsMultiplyModuloN(t *testing.T) {
	out := make([]uint64, 8)
	if err := KorobovGenerator(76, 1021, out); err != nil || out[0] != 1 {
		t.Fatal(out, err)
	}
	for j := range 7 {
		if out[j+1] != out[j]*76%1021 {
			t.Fatalf("step %d", j)
		}
	}
	if g := make([]uint64, 3); KorobovGenerator(76, 1021, g) != nil || !slices.Equal(g, []uint64{1, 76, 671}) {
		t.Fatal(g)
	}
}

func TestAZeroShiftMatchesTheLatticePoint(t *testing.T) {
	generator := make([]uint64, 8)
	if err := KorobovGenerator(76, 1021, generator); err != nil {
		t.Fatal(err)
	}
	for _, n := range []uint64{0, 1, 500, math.MaxUint64} {
		plain, shifted := make([]float64, 8), make([]float64, 8)
		if err := LatticePoint(n, 1021, generator, plain); err != nil {
			t.Fatal(err)
		}
		for _, zero := range []float64{0, math.Copysign(0, -1)} {
			shift := slices.Repeat([]float64{zero}, 8)
			if err := ShiftedLatticePoint(n, 1021, generator, shift, shifted); err != nil || !slices.Equal(plain, shifted) {
				t.Fatalf("n %d: %v %v", n, err, shifted)
			}
		}
	}
}

func TestThePointHasPeriodN(t *testing.T) {
	for _, n := range []uint64{0, 7, 88} {
		a, b := make([]float64, 2), make([]float64, 2)
		if err := LatticePoint(n, 89, []uint64{1, 55}, a); err != nil {
			t.Fatal(err)
		}
		if err := LatticePoint(n+89, 89, []uint64{1, 55}, b); err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(a, b) {
			t.Fatalf("n %d", n)
		}
	}
}

func TestAFailedCheckChangesNothing(t *testing.T) {
	g := []uint64{1, 55}
	out := []float64{0.25, 0.25}
	wide := []float64{0.25, 0.25, 0.25}
	if LatticePoint(3, 0, g, out) == nil || LatticePoint(3, 89, g, wide) == nil || LatticePoint(1, 89, nil, []float64{}) == nil {
		t.Fatal("a bad input was accepted")
	}
	if !slices.Equal(out, []float64{0.25, 0.25}) || !slices.Equal(wide, []float64{0.25, 0.25, 0.25}) {
		t.Fatal("out changed")
	}
	keep := []uint64{7, 7}
	if KorobovGenerator(5, 0, keep) == nil || !slices.Equal(keep, []uint64{7, 7}) || KorobovGenerator(5, 1, nil) != nil {
		t.Fatal("korobov")
	}
	if ShiftedLatticePoint(1, 89, g, []float64{0.5}, out) == nil {
		t.Fatal("short shift")
	}
	for _, shift := range [][]float64{{1, 0}, {-0.25, 0.5}, {0.5, math.NaN()}} {
		if ShiftedLatticePoint(1, 89, g, shift, out) == nil || !slices.Equal(out, []float64{0.25, 0.25}) {
			t.Fatalf("shift %v", shift)
		}
	}
}

func powerOfTwoShifts[T Float](t *testing.T) {
	for position := uint(1); position <= leastPosition[T](); position++ {
		shift := timesPow2Neg(T(1), position)
		want := T(0)
		if position <= 64 {
			want = shift
		}
		out := []T{1}
		if err := ShiftedLatticePoint(0, 1, []uint64{0}, []T{shift}, out); err != nil || out[0] != want {
			t.Fatalf("power -%d: %v %v", position, out[0], err)
		}
	}
}

func TestPowerOfTwoShiftsTruncateAtTheFixedPointBoundary(t *testing.T) {
	powerOfTwoShifts[float32](t)
	powerOfTwoShifts[float64](t)
}

// cbcReplay replays cbc.tsv (or cbc_f32.tsv): z rows exactly, e2 rows within k*eps*scale.
func cbcReplay[T Float](t *testing.T) {
	rows, declared := dataRowsOf[T](t, "cbc")
	var previous string
	var out []uint64
	var result T
	var err error
	for _, f := range rows {
		n, _ := intField(t, f[1])
		weights := parseWeights[T](t, f[2])
		if key := f[1] + ":" + f[2]; key != previous {
			out = make([]uint64, len(weights))
			result, err = CbcGenerator(n, weights, out, make([]T, n))
			previous = key
		}
		switch f[3] {
		case "error":
			if !errorMatches("invalid:"+f[5], err) {
				t.Fatalf("%v: got %v", f, err)
			}
		case "z":
			j := mustInt(t, f[4])
			if want, _ := intField(t, f[5]); out[j] != want {
				t.Fatalf("%v: got %d", f, out[j])
			}
		case "e2":
			if err != nil || !within(math.Abs(toF64(result)-num(t, f[5])), bound[T](t, f[6], f[7])) {
				t.Fatalf("%v: got %v, %v", f, result, err)
			}
		default:
			t.Fatalf("unknown variant %v", f)
		}
	}
	if len(rows) != declared || declared < 1000 {
		t.Fatalf("%d rows, declared %d", len(rows), declared)
	}
	t.Logf("cbc replay: %d rows", len(rows))
}

func TestCbcGeneratorReplaysTheOracle(t *testing.T) {
	both(t, "cbc", cbcReplay[float64], cbcReplay[float32])
}

func TestCbcGeneratorDirectCoordinatesAndZeroWeights(t *testing.T) {
	weights := []float64{1, 0.25, 0, 0.0625}
	for _, n := range []uint64{2, 3, 31, 64, 127} {
		out, work := make([]uint64, 4), make([]float64, n)
		e2, err := CbcGenerator(n, weights, out, work)
		if err != nil {
			t.Fatal(err)
		}
		var sum float64
		for k := range n {
			point := make([]float64, 4)
			if err := LatticePoint(k, n, out, point); err != nil {
				t.Fatal(err)
			}
			product := 1.0
			for j, x := range point {
				product *= 1 + float64(weights[j]*(6*x*x-6*x+1))
			}
			if math.Abs(product-work[k]) > 64*0x1p-52 {
				t.Fatalf("n %d k %d: %v vs %v", n, k, product, work[k])
			}
			sum += product
		}
		if math.Abs(e2-(sum/float64(n)-1)) > 64*0x1p-52 || out[2] != 1 {
			t.Fatalf("n %d: e2 %v, out %v", n, e2, out)
		}
		zero, err := CbcGenerator(n, make([]float64, 4), out, work)
		if err != nil || math.Float64bits(zero) != 0 || !slices.Equal(out, []uint64{1, 1, 1, 1}) {
			t.Fatalf("n %d: zero weights give %v %v %v", n, zero, out, err)
		}
	}
}

func TestCbcGeneratorValidationIsAtomicAndBoundariesWork(t *testing.T) {
	out, work := []uint64{7, 7}, []float64{9, 9}
	for _, w := range [][]float64{{1, -1}, {1, math.NaN()}, {1, math.Inf(1)}} {
		if _, err := CbcGenerator(2, w, out, work); err == nil || !slices.Equal(out, []uint64{7, 7}) || !slices.Equal(work, []float64{9, 9}) {
			t.Fatalf("weights %v: %v", w, err)
		}
	}
	var ln *LengthMismatchError
	if _, err := CbcGenerator(2, []float64{1}, out, work); !errors.As(err, &ln) || *ln != (LengthMismatchError{"out", 1, 2}) {
		t.Fatal(err)
	}
	if _, err := CbcGenerator(3, []float64{1, 1}, out, work); !errors.As(err, &ln) || *ln != (LengthMismatchError{"work", 3, 2}) {
		t.Fatal(err)
	}
	if _, err := CbcGenerator(2, nil, nil, work); err == nil {
		t.Fatal("empty weights")
	}
	if _, err := CbcGenerator(2, make([]float64, maxDimension+1), nil, work); err == nil {
		t.Fatal("too many weights")
	}
	if _, err := CbcGenerator(2, make([]float64, maxDimension), make([]uint64, maxDimension), work); err != nil {
		t.Fatal(err)
	}
	if _, err := CbcGenerator(1<<20, []float64{math.Copysign(0, -1)}, []uint64{0}, make([]float64, 1<<20)); err != nil {
		t.Fatal(err)
	}
}

func embeddedReplay[T Float](t *testing.T) {
	rows, declared := dataRowsOf[T](t, "embedded_lattice")
	for _, f := range rows {
		i, _ := intField(t, f[1])
		m, err := strconv.ParseUint(f[2], 10, 32)
		if err != nil {
			t.Fatal(err)
		}
		g := parseU64s[T](t, f[3])
		dim := mustInt(t, f[4])
		out, ints := slices.Repeat([]T{1}, dim), slices.Repeat([]uint64{math.MaxUint64}, dim)
		err, errInt := EmbeddedLatticePoint(i, uint32(m), g, out), EmbeddedLatticePointU64(i, uint32(m), g, ints)
		if f[5] == "error" {
			if fmt.Sprint(err) != fmt.Sprint(errInt) || (!errorMatches("invalid:"+f[7], err) && !errorMatches("length:"+f[7], err)) {
				t.Fatalf("%v: %v %v", f, err, errInt)
			}
			if !slices.Equal(ints, slices.Repeat([]uint64{math.MaxUint64}, dim)) || !slices.Equal(out, slices.Repeat([]T{1}, dim)) {
				t.Fatalf("%v: output changed", f)
			}
			continue
		}
		j := mustInt(t, f[6])
		want, _ := intField(t, f[9])
		if err != nil || errInt != nil || ints[j] != want {
			t.Fatalf("%v: %v %v %d", f, err, errInt, ints[j])
		}
		for _, value := range []string{f[7], f[8]} {
			if math.Float64bits(toF64(out[j])) != math.Float64bits(num(t, value)) {
				t.Fatalf("%v: got %v", f, out[j])
			}
		}
	}
	if len(rows) != declared || declared <= 9000 {
		t.Fatalf("%d rows, declared %d", len(rows), declared)
	}
	t.Logf("embedded replay: %d rows", len(rows))
}

func TestEmbeddedLatticePointReplaysTheOracle(t *testing.T) {
	both(t, "embedded", embeddedReplay[float64], embeddedReplay[float32])
}

func embeddedProperties[T Float](t *testing.T) {
	g := []uint64{1, 3, 0, 2, math.MaxUint64, 1 << 63, 123456789, 1<<63 + 7}
	for _, mMax := range []uint32{8, 10, 32, 63} {
		for m := range uint(8) {
			m++
			var embedded, rule []string
			for i := range uint64(1) << m {
				point, periodic, plain := make([]T, 8), make([]T, 8), make([]T, 8)
				ints, repeated := make([]uint64, 8), make([]uint64, 8)
				if err := EmbeddedLatticePoint(i, mMax, g, point); err != nil {
					t.Fatal(err)
				}
				if err := EmbeddedLatticePoint(i+1<<mMax, mMax, g, periodic); err != nil {
					t.Fatal(err)
				}
				if err := EmbeddedLatticePointU64(i, mMax, g, ints); err != nil {
					t.Fatal(err)
				}
				if err := EmbeddedLatticePointU64(i+1<<mMax, mMax, g, repeated); err != nil {
					t.Fatal(err)
				}
				if !slices.Equal(point, periodic) || !slices.Equal(ints, repeated) {
					t.Fatalf("m_max %d, i %d: not periodic", mMax, i)
				}
				for j, v := range point {
					exact := toF64(fromU64[T](ints[j])) / toF64(fromU64[T](1<<mMax))
					if toF64(v) != exact || v < 0 || v >= 1 {
						t.Fatalf("m_max %d, i %d, j %d: %v vs %v", mMax, i, j, v, exact)
					}
				}
				if err := LatticePoint(i, 1<<m, g, plain); err != nil {
					t.Fatal(err)
				}
				embedded, rule = append(embedded, fmt.Sprint(point)), append(rule, fmt.Sprint(plain))
			}
			slices.Sort(embedded)
			slices.Sort(rule)
			if !slices.Equal(embedded, rule) {
				t.Fatalf("m_max %d, m %d: prefix is not the smaller rule", mMax, m)
			}
		}
	}
}

func TestEmbeddedPrefixesPeriodAndIntegerAgreement(t *testing.T) {
	embeddedProperties[float64](t)
	embeddedProperties[float32](t)
}

func criterionReplay[T Float](t *testing.T) {
	rows, _ := dataRowsOf[T](t, "lattice_criterion")
	for _, f := range rows {
		n, _ := intField(t, f[1])
		got, err := LatticeCriterion(n, parseU64s[T](t, f[2]), parseWeights[T](t, f[3]))
		switch f[4] {
		case "error":
			if !errorMatches("invalid:"+f[5], err) && !errorMatches("length:"+f[5], err) {
				t.Fatalf("%v: %v", f, err)
			}
		case "e2":
			if err != nil || !within(math.Abs(toF64(got)-num(t, f[5])), bound[T](t, f[6], f[7])) {
				t.Fatalf("%v: got %v, %v", f, got, err)
			}
		default:
			t.Fatalf("unknown row %v", f)
		}
	}
	if len(rows) != 306 {
		t.Fatalf("%d rows", len(rows))
	}
	t.Logf("lattice criterion replay: %d rows", len(rows))
}

func TestLatticeCriterionReplaysTheOracle(t *testing.T) {
	both(t, "criterion", criterionReplay[float64], criterionReplay[float32])
}

func TestCbcAgreementPropertiesAndErrors(t *testing.T) {
	weights := []float64{1, 0.25, 0}
	for _, n := range []uint64{2, 31, 64, 127} {
		vector, work := make([]uint64, 3), make([]float64, n)
		expected, err := CbcGenerator(n, weights, vector, work)
		if err != nil {
			t.Fatal(err)
		}
		actual, err := LatticeCriterion(n, vector, weights)
		if err != nil || math.Abs(actual-expected) > 2*0x1p-52*math.Max(math.Abs(expected), 1) || actual < -8*0x1p-52 {
			t.Fatalf("n %d: %v %v %v", n, actual, expected, err)
		}
		if zero, err := LatticeCriterion(n, vector, make([]float64, 3)); err != nil || math.Float64bits(zero) != 0 {
			t.Fatalf("n %d: zero weights give %v", n, zero)
		}
		if larger, err := LatticeCriterion(n, vector, []float64{2, 0.25, 0}); err != nil || larger+64*0x1p-52 < actual {
			t.Fatalf("n %d: larger weights lower the criterion", n)
		}
	}
	var in *InvalidInputError
	if _, err := LatticeCriterion(1, []uint64{1}, []float64{1}); !errors.As(err, &in) || in.Name != "n_points" {
		t.Fatal(err)
	}
}
