package qmc

import (
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func TestSobolTableFixtureInputsMatchAllPaths(t *testing.T) {
	table, err := NewSobolTable[float64](MaxDimension)
	requireSobolOK(t, err)
	r := replayIntegers(t, "sobol_point_u64", func(c *Case) ([]uint64, error) {
		out := make([]uint64, c.Dim)
		return out, SobolPointU64With(table, c.N, out)
	})
	if r.Rows != 3242 || r.ErrorRows != 2 {
		t.Fatal(r)
	}
	sobolTableRows[float64](t)
	sobolTableRows[float32](t)
}

func sobolTableRows[T Float](t *testing.T) {
	table, err := NewSobolTable[T](MaxDimension)
	requireSobolOK(t, err)
	r := replayPoints[T](t, "sobol_point", func(c *Case) ([]T, error) {
		out := make([]T, c.Dim)
		err := SobolPointWith(table, c.N, out)
		if err == nil {
			active, makeErr := NewSobolTable[T](c.Dim)
			requireSobolOK(t, makeErr)
			batch := make([]T, c.Dim)
			requireSobolOK(t, SobolPointsWith(active, c.N, 1, batch))
			if !reflect.DeepEqual(out, batch) {
				t.Fatal(c, "batch differs")
			}
		}
		return out, err
	})
	if r.Rows != 3242 || r.ErrorRows != 2 {
		t.Fatal(r)
	}
}

func TestSobolTableRandomIndicesMatchLegacyAndBatch(t *testing.T) {
	sobolRandomIndices[float64](t)
	sobolRandomIndices[float32](t)
}

func sobolRandomIndices[T Float](t *testing.T) {
	table, err := NewSobolTable[T](16)
	requireSobolOK(t, err)
	for seed := uint64(0); seed < 100000; seed++ {
		n := Mix64(seed)
		dim := int(n%16) + 1
		var old, cached [16]uint64
		var oldF, cachedF [16]T
		requireSobolOK(t, SobolPointU64(n, old[:dim]))
		requireSobolOK(t, SobolPointU64With(table, n, cached[:dim]))
		requireSobolOK(t, SobolPoint(n, oldF[:dim]))
		requireSobolOK(t, SobolPointWith(table, n, cachedF[:dim]))
		if old != cached || oldF != cachedF {
			t.Fatal(n, dim)
		}
		var batch [32]T
		start := min(n, ^uint64(0)-1)
		requireSobolOK(t, SobolPointsWith(table, start, 2, batch[:]))
		for offset := 0; offset < 2; offset++ {
			var point [16]T
			requireSobolOK(t, SobolPointWith(table, start+uint64(offset), point[:]))
			for j, v := range point {
				if batch[offset*16+j] != v {
					t.Fatal(n, offset, j)
				}
			}
		}
	}
}

func TestSobolTableConsecutiveBatchesMatchPoints(t *testing.T) {
	sobolConsecutive[float64](t)
	sobolConsecutive[float32](t)
}

func sobolConsecutive[T Float](t *testing.T) {
	table, err := NewSobolTable[T](16)
	requireSobolOK(t, err)
	for _, start := range []uint64{0, (1 << 63) - 32768, ^uint64(0) - 65535} {
		batch := make([]T, 16*65536)
		requireSobolOK(t, SobolPointsWith(table, start, 65536, batch))
		for offset := 0; offset < 65536; offset++ {
			var point [16]T
			requireSobolOK(t, SobolPointWith(table, start+uint64(offset), point[:]))
			for j, v := range point {
				if batch[offset*16+j] != v {
					t.Fatal(start, offset, j)
				}
			}
		}
	}
}

func TestSobolTableInvalidInputsLeaveOutputUnchanged(t *testing.T) {
	sobolTableErrors[float64](t)
	sobolTableErrors[float32](t)
}

func sobolTableErrors[T Float](t *testing.T) {
	for _, dim := range []int{-1, 0, MaxDimension + 1} {
		_, err := NewSobolTable[T](dim)
		if !errorMatches("invalid:dim", err) {
			t.Fatal(dim, err)
		}
	}
	table, err := NewSobolTable[T](3)
	requireSobolOK(t, err)
	out := []T{7, 7, 7, 7, 7, 7}
	for _, c := range []struct {
		start uint64
		count int
		code  string
	}{
		{^uint64(0), 2, "invalid:start"},
		{0, int(^uint(0) >> 1), "invalid:count"},
		{0, 1, "length:out"},
		{^uint64(0), 3, "length:out"},
		{0, -1, "invalid:count"},
	} {
		if err := SobolPointsWith(table, c.start, c.count, out); !errorMatches(c.code, err) {
			t.Fatal(c, err)
		}
		for _, v := range out {
			if v != 7 {
				t.Fatal("changed output")
			}
		}
	}
	for _, length := range []int{0, 6} {
		if err := SobolPointWith(table, 0, out[:length]); !errorMatches("invalid:out", err) {
			t.Fatal(err)
		}
		fixed := []uint64{7, 7, 7, 7, 7, 7}
		if err := SobolPointU64With(table, 0, fixed[:length]); !errorMatches("invalid:out", err) {
			t.Fatal(err)
		}
		for j, v := range fixed {
			if v != 7 || out[j] != 7 {
				t.Fatal("changed output")
			}
		}
	}
	requireSobolOK(t, SobolPointsWith(table, ^uint64(0), 0, nil))
	end := make([]T, 3)
	requireSobolOK(t, SobolPointsWith(table, ^uint64(0), 1, end))
}

// Batch and SIMD forms in src/batch.rs are excluded: Go callers loop over scalar functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustFunctionPorts()
	found := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"discrepancy", "discrepancy_periodic", "halton", "hash", "lattice", "owen", "owen_sobol", "permuted", "radical", "sobol"} {
		source, err := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		requireSobolOK(t, err)
		prefix, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(prefix, -1) {
			name := match[1]
			found[name] = true
			value, ok := ports[name]
			if !ok || reflect.ValueOf(value).Kind() != reflect.Func || reflect.ValueOf(value).IsNil() {
				t.Errorf("Rust function %s has no Go function", name)
			}
		}
	}
	for name := range ports {
		if !found[name] {
			t.Errorf("Go mapping %s has no Rust function", name)
		}
	}
	if len(found) != 43 || len(ports) != 43 {
		t.Fatalf("Rust=%d Go=%d, want 43", len(found), len(ports))
	}
}

func rustFunctionPorts() map[string]any {
	return map[string]any{
		"weighted_l2_star_discrepancy_squared":  WeightedL2StarDiscrepancySquared[float64],
		"weighted_centered_discrepancy_squared": WeightedCenteredDiscrepancySquared[float64],
		"symmetric_discrepancy_squared":         SymmetricDiscrepancySquared[float64],
		"unanchored_discrepancy_squared":        UnanchoredDiscrepancySquared[float64],
		"l2_star_discrepancy_squared":           L2StarDiscrepancySquared[float64],
		"centered_discrepancy_squared":          CenteredDiscrepancySquared[float64],
		"star_discrepancy_1d":                   StarDiscrepancy1d[float64],
		"star_discrepancy_2d":                   StarDiscrepancy2d[float64],
		"wrap_around_discrepancy_squared":       WrapAroundDiscrepancySquared[float64],
		"mixture_discrepancy_squared":           MixtureDiscrepancySquared[float64],
		"nth_prime":                             NthPrime,
		"halton_point":                          HaltonPoint[float64],
		"mix64":                                 Mix64,
		"dimension_seed":                        DimensionSeed,
		"lattice_point":                         LatticePoint[float64],
		"korobov_generator":                     KorobovGenerator,
		"shifted_lattice_point":                 ShiftedLatticePoint[float64],
		"cbc_generator":                         CbcGenerator[float64],
		"lattice_criterion":                     LatticeCriterion[float64],
		"embedded_lattice_point":                EmbeddedLatticePoint[float64],
		"embedded_lattice_point_u64":            EmbeddedLatticePointU64,
		"owen_scramble_u64":                     OwenScrambleU64,
		"owen_van_der_corput":                   OwenVanDerCorput[float64],
		"owen_sobol_point":                      OwenSobolPoint[float64],
		"digital_shift_sobol_point":             DigitalShiftSobolPoint[float64],
		"lms_sobol_point_u64":                   LmsSobolPointU64,
		"lms_sobol_point":                       LmsSobolPoint[float64],
		"scrambled_radical_inverse":             ScrambledRadicalInverse[float64],
		"scrambled_halton_point":                ScrambledHaltonPoint[float64],
		"leaped_halton_point":                   LeapedHaltonPoint[float64],
		"permuted_radical_inverse":              PermutedRadicalInverse[float64],
		"permuted_halton_point":                 PermutedHaltonPoint[float64],
		"radical_inverse_exact":                 RadicalInverseExact,
		"radical_inverse":                       RadicalInverse[float64],
		"van_der_corput":                        VanDerCorput[float64],
		"unit_from_u64":                         UnitFromU64[float64],
		"sobol_point_u64":                       SobolPointU64,
		"sobol_point":                           SobolPoint[float64],
		"interlaced_sobol_point_u64":            InterlacedSobolPointU64,
		"interlaced_sobol_point":                InterlacedSobolPoint[float64],
		"sobol_point_u64_with":                  SobolPointU64With[float64],
		"sobol_point_with":                      SobolPointWith[float64],
		"sobol_points_with":                     SobolPointsWith[float64],
	}
}
