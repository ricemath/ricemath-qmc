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

type pair struct {
	name      string
	goFn, cFn any
}

func functions() []pair {
	return []pair{
		{"radical_inverse", qmc.RadicalInverse[float64], RadicalInverse},
		{"radical_inverse_f32", qmc.RadicalInverse[float32], RadicalInverseF32},
		{"van_der_corput", qmc.VanDerCorput[float64], VanDerCorput},
		{"van_der_corput_f32", qmc.VanDerCorput[float32], VanDerCorputF32},
		{"unit_from_u64", qmc.UnitFromU64[float64], UnitFromU64},
		{"unit_from_u64_f32", qmc.UnitFromU64[float32], UnitFromU64F32},
		{"nth_prime", qmc.NthPrime, NthPrime},
		{"halton_point", qmc.HaltonPoint[float64], HaltonPoint},
		{"halton_point_f32", qmc.HaltonPoint[float32], HaltonPointF32},
		{"mix64", qmc.Mix64, Mix64},
		{"dimension_seed", qmc.DimensionSeed, DimensionSeed},
		{"owen_van_der_corput", qmc.OwenVanDerCorput[float64], OwenVanDerCorput},
		{"owen_van_der_corput_f32", qmc.OwenVanDerCorput[float32], OwenVanDerCorputF32},
		{"owen_scramble_u64", qmc.OwenScrambleU64, OwenScrambleU64},
		{"scrambled_radical_inverse", qmc.ScrambledRadicalInverse[float64], ScrambledRadicalInverse},
		{"scrambled_radical_inverse_f32", qmc.ScrambledRadicalInverse[float32], ScrambledRadicalInverseF32},
		{"scrambled_halton_point", qmc.ScrambledHaltonPoint[float64], ScrambledHaltonPoint},
		{"scrambled_halton_point_f32", qmc.ScrambledHaltonPoint[float32], ScrambledHaltonPointF32},
		{"leaped_halton_point", qmc.LeapedHaltonPoint[float64], LeapedHaltonPoint},
		{"leaped_halton_point_f32", qmc.LeapedHaltonPoint[float32], LeapedHaltonPointF32},
		{"owen_sobol_point", qmc.OwenSobolPoint[float64], OwenSobolPoint},
		{"owen_sobol_point_f32", qmc.OwenSobolPoint[float32], OwenSobolPointF32},
		{"korobov_generator", qmc.KorobovGenerator, KorobovGenerator},
		{"lattice_point", qmc.LatticePoint[float64], LatticePoint},
		{"lattice_point_f32", qmc.LatticePoint[float32], LatticePointF32},
		{"shifted_lattice_point", qmc.ShiftedLatticePoint[float64], ShiftedLatticePoint},
		{"shifted_lattice_point_f32", qmc.ShiftedLatticePoint[float32], ShiftedLatticePointF32},
		{"cbc_generator", qmc.CbcGenerator[float64], CbcGenerator},
		{"cbc_generator_f32", qmc.CbcGenerator[float32], CbcGeneratorF32},
		{"lattice_criterion", qmc.LatticeCriterion[float64], LatticeCriterion},
		{"lattice_criterion_f32", qmc.LatticeCriterion[float32], LatticeCriterionF32},
		{"embedded_lattice_point", qmc.EmbeddedLatticePoint[float64], EmbeddedLatticePoint},
		{"embedded_lattice_point_f32", qmc.EmbeddedLatticePoint[float32], EmbeddedLatticePointF32},
		{"sobol_point", qmc.SobolPoint[float64], SobolPoint},
		{"sobol_point_f32", qmc.SobolPoint[float32], SobolPointF32},
		{"sobol_point_u64", qmc.SobolPointU64, SobolPointU64},
		{"l2_star_discrepancy_squared", qmc.L2StarDiscrepancySquared[float64], L2StarDiscrepancySquared},
		{"l2_star_discrepancy_squared_f32", qmc.L2StarDiscrepancySquared[float32], L2StarDiscrepancySquaredF32},
		{"centered_discrepancy_squared", qmc.CenteredDiscrepancySquared[float64], CenteredDiscrepancySquared},
		{"centered_discrepancy_squared_f32", qmc.CenteredDiscrepancySquared[float32], CenteredDiscrepancySquaredF32},
		{"wrap_around_discrepancy_squared", qmc.WrapAroundDiscrepancySquared[float64], WrapAroundDiscrepancySquared},
		{"wrap_around_discrepancy_squared_f32", qmc.WrapAroundDiscrepancySquared[float32], WrapAroundDiscrepancySquaredF32},
		{"mixture_discrepancy_squared", qmc.MixtureDiscrepancySquared[float64], MixtureDiscrepancySquared},
		{"mixture_discrepancy_squared_f32", qmc.MixtureDiscrepancySquared[float32], MixtureDiscrepancySquaredF32},
		{"symmetric_discrepancy_squared", qmc.SymmetricDiscrepancySquared[float64], SymmetricDiscrepancySquared},
		{"symmetric_discrepancy_squared_f32", qmc.SymmetricDiscrepancySquared[float32], SymmetricDiscrepancySquaredF32},
		{"unanchored_discrepancy_squared", qmc.UnanchoredDiscrepancySquared[float64], UnanchoredDiscrepancySquared},
		{"unanchored_discrepancy_squared_f32", qmc.UnanchoredDiscrepancySquared[float32], UnanchoredDiscrepancySquaredF32},
		{"weighted_l2_star_discrepancy_squared", qmc.WeightedL2StarDiscrepancySquared[float64], WeightedL2StarDiscrepancySquared},
		{"weighted_l2_star_discrepancy_squared_f32", qmc.WeightedL2StarDiscrepancySquared[float32], WeightedL2StarDiscrepancySquaredF32},
		{"weighted_centered_discrepancy_squared", qmc.WeightedCenteredDiscrepancySquared[float64], WeightedCenteredDiscrepancySquared},
		{"weighted_centered_discrepancy_squared_f32", qmc.WeightedCenteredDiscrepancySquared[float32], WeightedCenteredDiscrepancySquaredF32},
		{"star_discrepancy_1d", qmc.StarDiscrepancy1d[float64], StarDiscrepancy1d},
		{"star_discrepancy_1d_f32", qmc.StarDiscrepancy1d[float32], StarDiscrepancy1dF32},
		{"star_discrepancy_2d", qmc.StarDiscrepancy2d[float64], StarDiscrepancy2d},
		{"star_discrepancy_2d_f32", qmc.StarDiscrepancy2d[float32], StarDiscrepancy2dF32},
	}
}

func read(t testing.TB, path string) *fixture.Table {
	t.Helper()
	tb, err := fixture.Read("../../tests/" + path)
	if err != nil {
		t.Fatal(err)
	}
	return tb
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func integer(t testing.TB, s string) uint64 {
	t.Helper()
	if s == "-" {
		return 0
	}
	v, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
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
	if n > math.MaxUint32 {
		t.Fatal("base overflow")
	}
	return uint32(n)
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

func invoke(fn any, args []any) ([]float64, error) {
	f := reflect.ValueOf(fn)
	in := make([]reflect.Value, len(args))
	for i, a := range args {
		in[i] = reflect.ValueOf(a).Convert(f.Type().In(i))
	}
	result := f.Call(in)
	var err error
	var out []float64
	for _, v := range result {
		if v.Type().Implements(reflect.TypeFor[error]()) {
			if !v.IsNil() {
				err = v.Interface().(error)
			}
		} else if v.Kind() == reflect.Float32 || v.Kind() == reflect.Float64 {
			out = append(out, v.Convert(reflect.TypeFor[float64]()).Float())
		}
	}
	if len(out) == 0 && len(args) > 0 {
		v := in[len(in)-1]
		if v.Kind() == reflect.Slice {
			for j := 0; j < v.Len(); j++ {
				out = append(out, v.Index(j).Convert(reflect.TypeFor[float64]()).Float())
			}
		}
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
	case "leaped_halton_point", "hammersley_point":
		return []any{n, a, out}
	case "halton_points":
		return []any{n, d, make([]T, small(t, r[4]))}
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
	pairs := map[string]pair{}
	for _, p := range functions() {
		pairs[p.name] = p
	}
	equal, values, errs := 0, 0, 0
	var pure, via []float64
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
			pure, pe = invoke(p.goFn, pointArgs[T](t, r, cases))
			via, ce = invoke(p.cFn, pointArgs[T](t, r, cases))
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
		x, y := pure[j], via[j]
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
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func(g int) {
			defer wg.Done()
			for n := 0; n < 50; n++ {
				base := base(t, uint64(g))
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
		if r[0] == "sobol_point_u64" && r[8] == "-" {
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
