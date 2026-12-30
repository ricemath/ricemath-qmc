package qmc

import (
	"math"
	"testing"
)

// A result that overflows is an error of the weights, never a NaN or an infinity.
func TestOverflowOfWeightedResultsIsAnError(t *testing.T) {
	big := []float64{math.MaxFloat64, math.MaxFloat64}
	points := []float64{0.3, 0.6}
	if v, err := WeightedL2StarDiscrepancySquared(points, 2, big); err == nil {
		t.Fatalf("weighted l2 star gave %v", v)
	}
	if v, err := WeightedCenteredDiscrepancySquared(points, 2, big); err == nil {
		t.Fatalf("weighted centered gave %v", v)
	}
	if v, err := LatticeCriterion(31, []uint64{1, 12}, big); err == nil {
		t.Fatalf("lattice criterion gave %v", v)
	}
	if v, err := CbcGenerator(31, big, make([]uint64, 2), make([]float64, 31)); err == nil {
		t.Fatalf("cbc generator gave %v", v)
	}
}
