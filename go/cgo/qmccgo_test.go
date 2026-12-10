//go:build cgo && ricemath_capi

package qmccgo

import (
	"errors"
	"math"
	"math/big"
	"os"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	qmc "ricemath.com/qmc"
	"ricemath.com/qmc/internal/fixture"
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
	root := "../testdata/"
	if !strings.HasPrefix(path, "fixtures/") {
		// Repository-only file: it is not in the module zip.
		root = "../../tests/"
		if _, err := os.Stat(root + path); err != nil {
			if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
				t.Fatalf("%s: not found: %v", root+path, err)
			}
			t.Skipf("%s: not in a clone of the repository", path)
		}
	}
	v, err := fixture.Read(root + path)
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

// Given fresh Rust records, when both cgo precisions run, then every present export agrees.
func TestFreshNativeAgreement(t *testing.T) {
	path := os.Getenv("RICEMATH_QMC_FRESH_RESULTS")
	if path == "" {
		t.Fatal("RICEMATH_QMC_FRESH_RESULTS must name the fresh Rust records")
	}
	// #nosec G304 G703 -- The test runner supplies the native test artifact path.
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]int{}
	bad := 0
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "END ") {
			if line != "END "+strconv.Itoa(count) {
				t.Fatal("fresh wire count mismatch")
			}
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != 8 || fields[0] != "R" {
			t.Fatal("malformed fresh record")
		}
		count++
		id := small(t, fields[2])
		// Absent extension wrappers are exactly embedded u64 and IDs 38 through 44.
		if id == 37 || id >= 38 {
			continue
		}
		args := wireSlots(t, fields[4])
		want := wireSlots(t, fields[5])
		var got []uint64
		var callErr error
		if fields[1] == "f32" {
			got, callErr = freshCall[float32](t, id, args, true)
		} else {
			got, callErr = freshCall[float64](t, id, args, false)
		}
		if fields[6] != "0" {
			bad++
			checkFreshError(t, fields, callErr)
			continue
		}
		if callErr != nil || !reflect.DeepEqual(got, want) {
			t.Fatalf("%s: %x %v", line, got, callErr)
		}
		seen[fields[1]+":"+fields[2]]++
	}
	if len(seen) != 74 || bad != 20 || count != 9020 {
		t.Fatalf("coverage: %d functions/types, %d invalid, %d records", len(seen), bad, count)
	}
	for key, n := range seen {
		if n != 100 {
			t.Fatalf("%s: %d fresh inputs", key, n)
		}
	}
}

func wireSlots(t *testing.T, value string) []uint64 {
	t.Helper()
	if value == "-" {
		return nil
	}
	var out []uint64
	for _, slot := range strings.Split(value, ",") {
		v, err := strconv.ParseUint(slot, 16, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func freshCall[T qmc.Float](t *testing.T, id int, wire []uint64, single bool) ([]uint64, error) {
	t.Helper()
	// Entries follow the existing numbered wire catalog; missing extension rows stay absent.

	if id == 36 {
		n, d, e := RadicalInverseExact(wire[0], wireBase(t, wire[1]))
		if e != nil {
			return nil, e
		}
		return []uint64{n.Uint64(), new(big.Int).Rsh(n, 64).Uint64(), d.Uint64(), new(big.Int).Rsh(d, 64).Uint64()}, nil
	}
	call := freshInvocation[T]{}
	switch id {
	case 0, 9, 1, 2, 5, 3, 7, 4, 6, 8, 18, 19:
		freshArgs0(t, id, wire, &call)
	case 10, 11, 12, 13, 15, 14, 16, 35, 17:
		freshArgs1(t, id, wire, &call)
	case 20, 21, 22:
		freshArgs2(t, id, wire, &call)
	case 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34:
		freshArgs3(t, id, wire, &call)

	default:
		t.Fatalf("no fresh cgo route %d", id)
	}
	args, output, integers := call.args, call.output, call.integers
	var err error
	pairs := freshFunctions()
	index := 0
	if single {
		index = 1
	}
	in := make([]reflect.Value, len(args))
	for i, arg := range args {
		in[i] = reflect.ValueOf(arg)
	}
	result := reflect.ValueOf(pairs[id][index]).Call(in)
	for _, value := range result {
		if value.Type().Implements(reflect.TypeFor[error]()) && !value.IsNil() {
			if e, ok := value.Interface().(error); ok {
				err = e
			}
		}
	}
	if err != nil {
		for _, v := range output {
			if v != T(-13.25) {
				t.Fatal("failed call changed its output")
			}
		}
		return nil, err
	}
	return freshResult(id, result, output, integers)
}

func wireBase(t *testing.T, bits uint64) uint32 {
	t.Helper()
	value := math.Float64frombits(bits)
	if value < 0 || value > math.MaxUint32 || math.Trunc(value) != value {
		t.Fatal("invalid numeric base in native record")
	}
	return uint32(value)
}

func markedOutput[T qmc.Float](length int) []T {
	out := make([]T, length)
	for i := range out {
		out[i] = T(-13.25)
	}
	return out
}

func freshFunctions() map[int][2]any {
	return map[int][2]any{
		0: {RadicalInverse, RadicalInverseF32}, 1: {VanDerCorput, VanDerCorputF32},
		2: {UnitFromU64, UnitFromU64F32}, 3: {OwenVanDerCorput, OwenVanDerCorputF32},
		4: {NthPrime, NthPrime}, 5: {Mix64, Mix64}, 6: {DimensionSeed, DimensionSeed},
		7: {OwenScrambleU64, OwenScrambleU64}, 8: {HaltonPoint, HaltonPointF32},
		9:  {ScrambledRadicalInverse, ScrambledRadicalInverseF32},
		10: {ScrambledHaltonPoint, ScrambledHaltonPointF32}, 11: {LeapedHaltonPoint, LeapedHaltonPointF32},
		12: {OwenSobolPoint, OwenSobolPointF32}, 13: {HammersleyPoint, HammersleyPointF32},
		14: {HaltonPoints, HaltonPointsF32}, 15: {KorobovGenerator, KorobovGenerator},
		16: {LatticePoint, LatticePointF32}, 17: {ShiftedLatticePoint, ShiftedLatticePointF32},
		18: {SobolPoint, SobolPointF32}, 19: {SobolPointU64, SobolPointU64},
		20: {SobolPointU64With[float64], SobolPointU64With[float32]},
		21: {SobolPointWith, SobolPointWithF32}, 22: {SobolPointsWith, SobolPointsWithF32},
		23: {L2StarDiscrepancySquared, L2StarDiscrepancySquaredF32},
		24: {CenteredDiscrepancySquared, CenteredDiscrepancySquaredF32},
		25: {WrapAroundDiscrepancySquared, WrapAroundDiscrepancySquaredF32},
		26: {MixtureDiscrepancySquared, MixtureDiscrepancySquaredF32},
		27: {SymmetricDiscrepancySquared, SymmetricDiscrepancySquaredF32},
		28: {UnanchoredDiscrepancySquared, UnanchoredDiscrepancySquaredF32},
		29: {WeightedL2StarDiscrepancySquared, WeightedL2StarDiscrepancySquaredF32},
		30: {WeightedCenteredDiscrepancySquared, WeightedCenteredDiscrepancySquaredF32},
		31: {StarDiscrepancy1d, StarDiscrepancy1dF32}, 32: {StarDiscrepancy2d, StarDiscrepancy2dF32},
		33: {CbcGenerator, CbcGeneratorF32}, 34: {LatticeCriterion, LatticeCriterionF32},
		35: {EmbeddedLatticePoint, EmbeddedLatticePointF32},
	}
}

type freshInvocation[T qmc.Float] struct {
	args     []any
	output   []T
	integers []uint64
}

func freshArgs0[T qmc.Float](t *testing.T, id int, wire []uint64, call *freshInvocation[T]) {
	t.Helper()
	num := func(i int) int { return int(math.Float64frombits(wire[i])) }
	var args []any
	var output []T
	var integers []uint64
	switch id {
	case 0, 9:
		args = []any{wire[0], wireBase(t, wire[1])}
		if id == 9 {
			args = append(args, wire[2])
		}
	case 1, 2, 5:
		args = []any{wire[0]}
	case 3, 7:
		args = []any{wire[0], wire[1]}
	case 4:
		args = []any{num(0)}
	case 6:
		args = []any{wire[0], num(1)}
	case 8, 18, 19:
		output = markedOutput[T](num(1))
		args = []any{wire[0], output}
		if id == 19 {
			integers = make([]uint64, num(1))
			args[1] = integers
		}

	}
	call.args = args
	call.output = output
	call.integers = integers
}

func freshArgs1[T qmc.Float](t *testing.T, id int, wire []uint64, call *freshInvocation[T]) {
	t.Helper()
	num := func(i int) int { return int(math.Float64frombits(wire[i])) }
	values := func(start, end int) []T {
		out := make([]T, end-start)
		for i := range out {
			out[i] = T(math.Float64frombits(wire[start+i]))
		}
		return out
	}
	var args []any
	var output []T
	var integers []uint64
	switch id {
	case 10, 11, 12, 13, 15:
		output = markedOutput[T](num(2))
		args = []any{wire[0], wire[1], output}
		if id == 15 {
			integers = make([]uint64, num(2))
			args[2] = integers
		}
	case 14:
		output = markedOutput[T](num(2))
		args = []any{wire[0], num(1), output}
	case 16, 35:
		output = markedOutput[T](num(2))
		args = []any{wire[0], wire[1], wire[3:], output}
		if id == 35 {
			args[1] = wireBase(t, wire[1])
		}
	case 17:
		output = markedOutput[T](num(2))
		stop := 4 + num(3)
		args = []any{wire[0], wire[1], wire[4:stop], values(stop, len(wire)), output}

	}
	call.args = args
	call.output = output
	call.integers = integers
}

func freshArgs2[T qmc.Float](t *testing.T, id int, wire []uint64, call *freshInvocation[T]) {
	t.Helper()
	num := func(i int) int { return int(math.Float64frombits(wire[i])) }
	var args []any
	var output []T
	var integers []uint64
	var table *SobolTable[T]
	var err error
	switch id {
	case 20, 21, 22:
		table, err = NewSobolTable[T](num(0))
		if err != nil {
			t.Fatal(err)
		}
		if id == 20 {
			integers = make([]uint64, num(2))
			// Reflection calls the typed table wrapper below.
			args = []any{table, wire[1], integers}
		} else {
			length := num(2)
			if id == 22 {
				length = num(3)
			}
			output = markedOutput[T](length)
			args = []any{table, wire[1], output}
			if id == 22 {
				args = []any{table, wire[1], num(2), output}
			}

		}
	}
	call.args = args
	call.output = output
	call.integers = integers
}

func freshArgs3[T qmc.Float](t *testing.T, id int, wire []uint64, call *freshInvocation[T]) {
	t.Helper()
	num := func(i int) int { return int(math.Float64frombits(wire[i])) }
	values := func(start, end int) []T {
		out := make([]T, end-start)
		for i := range out {
			out[i] = T(math.Float64frombits(wire[start+i]))
		}
		return out
	}
	var args []any
	var integers []uint64
	switch id {
	case 23, 24, 25, 26, 27, 28:
		args = []any{values(1, len(wire)), num(0)}
	case 29, 30:
		stop := 2 + num(1)
		args = []any{values(2, stop), num(0), values(stop, len(wire))}
	case 31, 32:
		args = []any{values(1, len(wire)), make([]T, num(0))}
	case 33:
		integers = make([]uint64, num(1))
		args = []any{wire[0], values(3, len(wire)), integers, make([]T, num(2))}
	case 34:
		stop := 2 + num(1)
		args = []any{wire[0], wire[2:stop], values(stop, len(wire))}

	}
	call.args = args
	call.integers = integers
}

func checkFreshError(t *testing.T, fields []string, callErr error) {
	t.Helper()
	kind := "invalid:"
	if small(t, fields[6])%256 == 2 {
		kind = "length:"
		var mismatch *qmc.LengthMismatchError
		if !errors.As(callErr, &mismatch) || mismatch.Expected != 2 || mismatch.Got != 1 {
			t.Fatalf("generator length detail: %v", callErr)
		}
	}
	if errorKey(callErr) != kind+fields[7] {
		t.Fatalf("%v: %v", fields, callErr)
	}
}

func freshResult[T qmc.Float](id int, result []reflect.Value, output []T, integers []uint64) ([]uint64, error) {
	if id == 4 {
		return []uint64{math.Float64bits(float64(result[0].Uint()))}, nil
	}
	if id == 5 || id == 6 || id == 7 {
		return []uint64{result[0].Uint()}, nil
	}
	if integers != nil {
		if id == 33 {
			integers = append(integers, math.Float64bits(result[0].Float()))
		}
		return integers, nil
	}
	if output == nil {
		return []uint64{math.Float64bits(result[0].Float())}, nil
	}
	var out []uint64
	for _, v := range output {
		out = append(out, math.Float64bits(float64(v)))
	}
	return out, nil
}
