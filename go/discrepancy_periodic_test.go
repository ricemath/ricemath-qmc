package qmc

import (
	"errors"
	"math"
	"testing"
)

func TestWrapAroundDiscrepancySquaredReplaysTheFixtures(t *testing.T) {
	r := replayDiscrepancy(t, "wrap_around_discrepancy_squared", WrapAroundDiscrepancySquared[float64])
	r32 := replayDiscrepancy(t, "wrap_around_discrepancy_squared", WrapAroundDiscrepancySquared[float32])
	if r.Rows != 12 || r.XRows != 12 || r32.Rows != 12 || r32.XRows != 12 {
		t.Fatalf("reports %+v %+v", r, r32)
	}
}

func TestMixtureDiscrepancySquaredReplaysTheFixtures(t *testing.T) {
	r := replayDiscrepancy(t, "mixture_discrepancy_squared", MixtureDiscrepancySquared[float64])
	r32 := replayDiscrepancy(t, "mixture_discrepancy_squared", MixtureDiscrepancySquared[float32])
	if r.Rows != 12 || r.XRows != 12 || r32.Rows != 12 || r32.XRows != 12 {
		t.Fatalf("reports %+v %+v", r, r32)
	}
}

func TestWrapAroundIsInvariantUnderAQuarterShift(t *testing.T) {
	set := pointSets[float64](t)["h64_d5"]
	y, err := WrapAroundDiscrepancySquared(set.Points, set.Dim)
	if err != nil {
		t.Fatal(err)
	}
	shifted := make([]float64, len(set.Points))
	for i, v := range set.Points {
		shifted[i] = v + 0.25
		if shifted[i] >= 1 {
			shifted[i]--
		}
	}
	z, err := WrapAroundDiscrepancySquared(shifted, set.Dim)
	if err != nil || math.Abs(y-z) >= 1e-12 {
		t.Fatalf("y=%e z=%e err=%v", y, z, err)
	}
}

func TestMixtureIsInvariantUnderReflectionOfCoordinate2(t *testing.T) {
	set := pointSets[float64](t)["h64_d5"]
	y, err := MixtureDiscrepancySquared(set.Points, set.Dim)
	if err != nil {
		t.Fatal(err)
	}
	reflected := append([]float64(nil), set.Points...)
	for i := 2; i < len(reflected); i += set.Dim {
		reflected[i] = 1 - reflected[i]
	}
	z, err := MixtureDiscrepancySquared(reflected, set.Dim)
	if err != nil || math.Abs(y-z) >= 1e-12 {
		t.Fatalf("y=%e z=%e err=%v", y, z, err)
	}
}

func rejectsDimZeroAndNaN[T Float](t *testing.T, f func([]T, int) (T, error)) {
	t.Helper()
	cases := []struct {
		points []T
		dim    int
		name   string
	}{
		{[]T{0.5}, 0, "dim"},
		{[]T{T(math.NaN())}, 1, "points"},
	}
	for _, c := range cases {
		_, err := f(c.points, c.dim)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != c.name {
			t.Errorf("dim %d: got %v, want InvalidInput %s", c.dim, err, c.name)
		}
	}
}

func TestDimZeroAndANaNCoordinateAreInvalidInput(t *testing.T) {
	rejectsDimZeroAndNaN(t, WrapAroundDiscrepancySquared[float64])
	rejectsDimZeroAndNaN(t, MixtureDiscrepancySquared[float64])
	rejectsDimZeroAndNaN(t, WrapAroundDiscrepancySquared[float32])
	rejectsDimZeroAndNaN(t, MixtureDiscrepancySquared[float32])
}

func TestWrapAroundOfOnePointInDimension1IsOneSixth(t *testing.T) {
	for _, x := range []float64{0, 0.25, 0.5, 1} {
		y, err := WrapAroundDiscrepancySquared([]float64{x}, 1)
		if err != nil || math.Abs(y-1.0/6.0) >= 1e-15 {
			t.Fatalf("x=%v y=%e err=%v", x, y, err)
		}
	}
}
