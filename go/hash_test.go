package qmc

import (
	"math"
	"testing"
)

func TestMix64ReplaysTheFixtures(t *testing.T) {
	r := replayIntegers(t, "mix64", func(c *Case) ([]uint64, error) { return []uint64{Mix64(c.N)}, nil })
	if r.Rows != 6 || r.ErrorRows != 0 {
		t.Fatalf("report %+v", r)
	}
}

func TestDimensionSeedReplaysTheFixtures(t *testing.T) {
	r := replayIntegers(t, "dimension_seed", func(c *Case) ([]uint64, error) { return []uint64{DimensionSeed(c.N, smallIndex(c.A))}, nil })
	if r.Rows != 9 || r.ErrorRows != 0 {
		t.Fatalf("report %+v", r)
	}
}

func TestMix64IsABijectionOnASample(t *testing.T) {
	inputs := map[uint64]bool{^uint64(0): true}
	for i := range uint64(4096) {
		inputs[i] = true
	}
	for b := range 64 {
		inputs[1<<b] = true
	}
	outputs := map[uint64]bool{}
	for x := range inputs {
		outputs[Mix64(x)] = true
	}
	if len(outputs) != len(inputs) {
		t.Fatalf("%d outputs for %d inputs", len(outputs), len(inputs))
	}
	for _, x := range []uint64{0, 12345, ^uint64(0)} {
		for b := range 64 {
			if Mix64(x) == Mix64(x^(1<<b)) {
				t.Fatalf("x %d bit %d", x, b)
			}
		}
	}
}

func TestDimensionSeedIsTheStatedFormula(t *testing.T) {
	for _, seed := range []uint64{0, 1, 0xDEADBEEF, ^uint64(0)} {
		seen := map[uint64]bool{}
		for j := range 1000 {
			s := DimensionSeed(seed, j)
			if s != Mix64(seed^Mix64(indexBits(j)+1)) || seen[s] {
				t.Fatalf("seed %d j %d", seed, j)
			}
			seen[s] = true
		}
	}
}

func TestMix64IsNotTheIdentityAndDependsOnEachBit(t *testing.T) {
	if Mix64(0) == 0 {
		t.Fatal("Mix64(0) is 0")
	}
	for b := range 64 {
		if Mix64(1<<b) == Mix64(0) {
			t.Fatalf("bit %d", b)
		}
	}
	if DimensionSeed(1, 0) == DimensionSeed(1, 1) || DimensionSeed(1, 0) == DimensionSeed(2, 0) {
		t.Fatal("seeds are equal")
	}
}

// smallIndex is a fixture index as an int; a value above MaxInt32 is clamped.
func smallIndex(a uint64) int {
	if a > math.MaxInt32 {
		return math.MaxInt32
	}
	return int(a)
}
