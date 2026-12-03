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
