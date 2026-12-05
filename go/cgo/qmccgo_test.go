//go:build cgo

package qmccgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	qmc "github.com/ricemath/ricemath-qmc-rust/go"
	"github.com/ricemath/ricemath-qmc-rust/go/internal/fixture"
)

func functions() map[string][2]any {
	return map[string][2]any{
		"radical_inverse":               {qmc.RadicalInverse[float64], RadicalInverse},
		"radical_inverse_f32":           {qmc.RadicalInverse[float32], RadicalInverseF32},
		"van_der_corput":                {qmc.VanDerCorput[float64], VanDerCorput},
		"van_der_corput_f32":            {qmc.VanDerCorput[float32], VanDerCorputF32},
		"unit_from_u64":                 {qmc.UnitFromU64[float64], UnitFromU64},
		"unit_from_u64_f32":             {qmc.UnitFromU64[float32], UnitFromU64F32},
		"halton_point":                  {qmc.HaltonPoint[float64], HaltonPoint},
		"halton_point_f32":              {qmc.HaltonPoint[float32], HaltonPointF32},
		"owen_van_der_corput":           {qmc.OwenVanDerCorput[float64], OwenVanDerCorput},
		"owen_van_der_corput_f32":       {qmc.OwenVanDerCorput[float32], OwenVanDerCorputF32},
		"scrambled_radical_inverse":     {qmc.ScrambledRadicalInverse[float64], ScrambledRadicalInverse},
		"scrambled_radical_inverse_f32": {qmc.ScrambledRadicalInverse[float32], ScrambledRadicalInverseF32},
		"scrambled_halton_point":        {qmc.ScrambledHaltonPoint[float64], ScrambledHaltonPoint},
		"scrambled_halton_point_f32":    {qmc.ScrambledHaltonPoint[float32], ScrambledHaltonPointF32},
		"leaped_halton_point":           {qmc.LeapedHaltonPoint[float64], LeapedHaltonPoint},
		"leaped_halton_point_f32":       {qmc.LeapedHaltonPoint[float32], LeapedHaltonPointF32},
		"owen_sobol_point":              {qmc.OwenSobolPoint[float64], OwenSobolPoint},
		"owen_sobol_point_f32":          {qmc.OwenSobolPoint[float32], OwenSobolPointF32},
		"lattice_point":                 {qmc.LatticePoint[float64], LatticePoint},
		"lattice_point_f32":             {qmc.LatticePoint[float32], LatticePointF32},
		"shifted_lattice_point":         {qmc.ShiftedLatticePoint[float64], ShiftedLatticePoint},
		"shifted_lattice_point_f32":     {qmc.ShiftedLatticePoint[float32], ShiftedLatticePointF32},
		"sobol_point":                   {qmc.SobolPoint[float64], SobolPoint},
		"sobol_point_f32":               {qmc.SobolPoint[float32], SobolPointF32},
	}
}

func checked[T any](t testing.TB, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func read(t testing.TB, path string) *fixture.Table {
	t.Helper()
	v, err := fixture.Read("../../tests/" + path)
	return checked(t, v, err)
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	return checked(t, v, err)
}

func integer(t testing.TB, s string) uint64 {
	t.Helper()
	if s == "-" {
		return 0
	}
	v, err := strconv.ParseUint(s, 10, 64)
	return checked(t, v, err)
}

func small(t testing.TB, s string) int {
	t.Helper()
	n, err := strconv.Atoi(s)
	if err != nil || n < 0 {
		t.Fatalf("invalid size %s", s)
	}
	return n
}

func base(t testing.TB, n uint64) uint32 {
	t.Helper()
	if n <= math.MaxUint32 {
		return uint32(n)
	}
	t.Fatal("base overflow")
	return 0
}

func errorKey(err error) string {
	if err == nil {
		return "-"
	}
	var i *qmc.InvalidInputError
	var l *qmc.LengthMismatchError
	if errors.As(err, &i) {
		return "invalid:" + i.Name
	}
	if errors.As(err, &l) {
		return "length:" + l.Name
	}
	return err.Error()
}

func invoke[T qmc.Float](t testing.TB, fn any, args []any) ([]T, error) {
	t.Helper()
	in := make([]reflect.Value, len(args))
	for i, a := range args {
		in[i] = reflect.ValueOf(a)
	}
	result := reflect.ValueOf(fn).Call(in)
	var err error
	if value := result[len(result)-1]; value.Type().Implements(reflect.TypeFor[error]()) && !value.IsNil() {
		var ok bool
		err, ok = value.Interface().(error)
		if !ok {
			t.Fatal("function result does not implement error")
		}
	}
	if result[0].Kind() == reflect.Float32 || result[0].Kind() == reflect.Float64 {
		value, ok := result[0].Interface().(T)
		if !ok {
			t.Fatal("function result has the wrong float type")
		}
		return []T{value}, err
	}
	out, ok := args[len(args)-1].([]T)
	if !ok {
		t.Fatal("function output has the wrong slice type")
	}
	return out, err
}

func floats[T qmc.Float](s []float64) []T {
	out := make([]T, len(s))
	for i, v := range s {
		out[i] = T(v)
	}
	return out
}

func pointArgs[T qmc.Float](t testing.TB, r []string, cases map[string][]string) []any {
	t.Helper()
	n, d, a, b := integer(t, r[2]), small(t, r[3]), integer(t, r[4]), integer(t, r[5])
	out := make([]T, d)
	switch r[0] {
	case "radical_inverse":
		return []any{n, base(t, a)}
	case "van_der_corput", "unit_from_u64":
		return []any{n}
	case "scrambled_radical_inverse":
		return []any{n, base(t, a), b}
	case "owen_van_der_corput":
		return []any{n, b}
	case "halton_point", "sobol_point":
		return []any{n, out}
	case "scrambled_halton_point", "owen_sobol_point":
		return []any{n, b, out}
	case "leaped_halton_point":
		return []any{n, a, out}
	case "lattice_point", "shifted_lattice_point":
		c := cases[r[1]]
		var g []uint64
		for _, s := range strings.Split(c[1], ",") {
			g = append(g, integer(t, s))
		}
		args := []any{n, a, g}
		if r[0] == "shifted_lattice_point" {
			v, err := fixture.Floats(c[2], ",")
			if err != nil {
				t.Fatal(err)
			}
			args = append(args, floats[T](v))
		}
		return append(args, out)
	}
	t.Fatalf("unhandled point function %s", r[0])
	return nil
}

func pointReplay[T qmc.Float](t *testing.T, suffix string) {
	t.Helper()
	tb := read(t, "fixtures/points"+suffix+".tsv")
	cases := map[string][]string{}
	for _, r := range read(t, "fixtures/cases.tsv").Rows {
		cases[r[0]] = r
	}
	pairs := functions()
	equal, values, errs := 0, 0, 0
	var pure, via []T
	var pe, ce error
	for _, r := range tb.Rows {
		p, ok := pairs[r[0]+suffix]
		if !ok {
			if r[0] == "hammersley_point" || r[0] == "halton_points" {
				continue
			}
			t.Fatalf("missing wrapper %s", r[0]+suffix)
		}
		if r[6] == "0" || r[6] == "-" {
			pure, pe = invoke[T](t, p[0], pointArgs[T](t, r, cases))
			via, ce = invoke[T](t, p[1], pointArgs[T](t, r, cases))
		}
		if r[11] != "-" {
			errs++
			if errorKey(pe) != r[11] || errorKey(ce) != r[11] {
				t.Errorf("%v: %v / %v", r, pe, ce)
			}
			continue
		}
		j := small(t, r[6])
		if pe != nil || ce != nil || j >= len(pure) || j >= len(via) {
			t.Fatalf("%v: %v / %v", r, pe, ce)
		}
		x, y := float64(pure[j]), float64(via[j])
		values++
		if math.Float64bits(x) == math.Float64bits(y) {
			equal++
		}
		checkPoint(t, r, x, y, suffix)

	}
	t.Logf("%s: equal bits %d/%d value rows; %d error rows", suffix, equal, values, errs)
}

func TestPointAgreement(t *testing.T) { pointReplay[float64](t, ""); pointReplay[float32](t, "_f32") }

func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for g := uint64(0); g < 8; g++ {
		wg.Add(1)
		go func(g uint64) {
			defer wg.Done()
			for n := 0; n < 50; n++ {
				base := base(t, g)
				x, e := RadicalInverse(uint64(n), base)
				y, f := qmc.RadicalInverse[float64](uint64(n), base)
				if x != y || errorKey(e) != errorKey(f) {
					t.Errorf("goroutine %d: %g %v / %g %v", g, x, e, y, f)
				}
			}
		}(g)
	}
	wg.Wait()
}

func benchmarkWeighted(b *testing.B, run func([]float64, int, []float64) (float64, error)) {
	tb := read(b, "data/weighted_discrepancy.tsv")
	r := tb.Rows[0]
	dim, n := small(b, r[3]), small(b, r[2])
	points := make([]float64, n*dim)
	for i := 0; i < n; i++ {
		if err := qmc.HaltonPoint(uint64(i), points[i*dim:(i+1)*dim]); err != nil {
			b.Fatal(err)
		}
	}
	w, err := fixture.Floats(r[4], ",")
	if err != nil {
		b.Fatal(err)
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := run(points, dim, w); err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkSobol(b *testing.B, run func(uint64, []uint64) error) {
	tb := read(b, "fixtures/integers.tsv")
	for _, r := range tb.Rows {
		if r[0] != "sobol_point_u64" || r[8] != "-" {
			continue
		}
		n := integer(b, r[2])
		out := make([]uint64, small(b, r[3]))
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			if err := run(n, out); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no Sobol row")
}

func BenchmarkWeightedL2StarDiscrepancySquaredGo(b *testing.B) {
	benchmarkWeighted(b, qmc.WeightedL2StarDiscrepancySquared[float64])
}

func BenchmarkWeightedL2StarDiscrepancySquaredCgo(b *testing.B) {
	benchmarkWeighted(b, WeightedL2StarDiscrepancySquared)
}
func BenchmarkSobolPointU64Go(b *testing.B)  { benchmarkSobol(b, qmc.SobolPointU64) }
func BenchmarkSobolPointU64Cgo(b *testing.B) { benchmarkSobol(b, SobolPointU64) }

func checkPoint(t *testing.T, r []string, x, y float64, suffix string) {
	t.Helper()
	o := number(t, r[7])
	if math.Float64bits(x) != math.Float64bits(o) || math.Float64bits(y) != math.Float64bits(o) || !(y >= 0 && y < 1) {
		t.Errorf("%v: Go %g C %g", r, x, y)
	}
	eps := math.Ldexp(1, -52)
	if suffix != "" {
		eps = math.Ldexp(1, -23)
	}
	if r[10] != "-" && (!(math.Abs(x-number(t, r[10])) <= 2*eps) || !(math.Abs(y-number(t, r[10])) <= 2*eps)) {
		t.Errorf("route X: %v", r)
	}
}
