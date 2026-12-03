package qmc_test

import (
	"errors"
	"fmt"
	"strconv"
	"strings"

	qmc "github.com/ricemath/ricemath-qmc-rust/go"
	"github.com/ricemath/ricemath-qmc-rust/go/internal/fixture"
)

func ExampleWeightedL2StarDiscrepancySquared() {
	// docs:start
	points := make([]float64, 1)
	if err := qmc.HaltonPoint(0, points); err != nil {
		panic(err)
	}
	squared, err := qmc.WeightedL2StarDiscrepancySquared(points, 1, []float64{1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("weighted L2-star squared: %.10g\n", squared)
	// docs:end

	// Output:
	// weighted L2-star squared: 0.3333333333
}

// exampleFixtureSet reads the represented coordinates, preserving the fixture's
// quantization rather than regenerating a different point set.
func exampleFixtureSet(name string) []float64 {
	table, err := fixture.Read("../tests/fixtures/sets.tsv")
	if err != nil {
		panic(err)
	}
	var points []float64
	for _, row := range table.Rows {
		if row[table.Col("set")] != name {
			continue
		}
		for _, field := range strings.Split(row[table.Col("point")], ",") {
			value, err := strconv.ParseFloat(field, 64)
			if err != nil {
				panic(err)
			}
			points = append(points, value)
		}
	}
	return points
}

func ExampleWrapAroundDiscrepancySquared() {
	squared, err := qmc.WrapAroundDiscrepancySquared(exampleFixtureSet("h16_d2"), 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("wrap-around squared: %.10g\n", squared)
	// Output:
	// wrap-around squared: 0.004043314711
}

func ExampleLatticePoint() {
	out := make([]float64, 2)
	if err := qmc.LatticePoint(0, 89, []uint64{1, 55}, out); err != nil {
		panic(err)
	}
	fmt.Printf("lattice point: %.10g\n", out)
	// Output:
	// lattice point: [0 0]
}

func ExampleOwenScrambleU64() {
	fmt.Printf("scrambled fixed-point numerator: %d\n", qmc.OwenScrambleU64(0, 0))
	// Output:
	// scrambled fixed-point numerator: 2460339124388995611
}

func Example_errors() {
	// docs:start
	_, err := qmc.RadicalInverse[float64](5, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, qmc.ErrInvalidInput))
	var detail *qmc.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("%s: %s\n", detail.Name, detail.Reason)
	}
	// docs:end

	// Output:
	// invalid input: true
	// base: must be at least 2
}
