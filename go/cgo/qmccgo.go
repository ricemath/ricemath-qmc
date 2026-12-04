//go:build cgo

package qmccgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_qmc_capi.a -ldl -lpthread -lm
#include "ricemath_qmc.h"
*/
import "C"

import (
	"fmt"
	"math/big"
	"unsafe"

	qmc "github.com/ricemath/ricemath-qmc-rust/go"
)

// ptr supplies non-null storage even for empty slices; C checks lengths itself.
func ptr[T any](s []T) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&s[0])
}

func status(code C.int32_t, d *C.rm_qmc_error_detail, names ...string) error {
	if code == 0 {
		return nil
	}
	name := C.GoString(&d.field[0])
	position := int(code)/256 - 1
	if position >= 0 && position < len(names) {
		name = names[position]
	}
	switch int(code) % 256 {
	case C.RM_QMC_INVALID_INPUT:
		return &qmc.InvalidInputError{Name: name, Reason: C.GoString(&d.reason[0])}
	case C.RM_QMC_LENGTH_MISMATCH:
		return &qmc.LengthMismatchError{Name: name, Expected: int(d.expected), Got: int(d.found)}
	default:
		return fmt.Errorf("qmc C status %s (%d)", C.GoString(C.rm_qmc_error_kind_name(code)), int(code))
	}
}

func dimension(dim int) C.size_t {
	if dim < 0 {
		return 0
	}
	return C.size_t(dim)
}

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func scalar[T qmc.Float](f func(unsafe.Pointer, *C.rm_qmc_error_detail) C.int32_t, names ...string) (T, error) {
	var value T
	var detail C.rm_qmc_error_detail
	code := f(unsafe.Pointer(&value), &detail)
	return value, status(code, &detail, names...)
}
func value[T any](v T, err error) T { must(err); return v }

// SobolTable owns immutable C directions for up to 64 dimensions. Construct before use.
type SobolTable[T qmc.Float] struct {
	data  C.rm_qmc_sobol_table
	valid bool
}

// NewSobolTable creates a caller-owned C table for the requested dimension.
func NewSobolTable[T qmc.Float](dim int) (*SobolTable[T], error) {
	var d C.rm_qmc_error_detail
	table := new(SobolTable[T])
	err := status(C.rm_qmc_sobol_table_init(C.size_t(dim), &table.data, &d), &d, "dim", "out")
	if err != nil {
		return nil, err
	}
	table.valid = true
	return table, nil
}

func tableData[T qmc.Float](table *SobolTable[T]) (*C.rm_qmc_sobol_table, error) {
	if table == nil || !table.valid {
		return nil, &qmc.InvalidInputError{Name: "table", Reason: "construct with NewSobolTable"}
	}
	return &table.data, nil
}

// RadicalInverseExact returns independently owned exact numerator and denominator.
func RadicalInverseExact(n uint64, base uint32) (num, den *big.Int, err error) {
	var d C.rm_qmc_error_detail
	var out C.rm_qmc_fraction
	err = status(C.rm_qmc_radical_inverse_exact(C.uint64_t(n), C.uint32_t(base), &out, &d), &d, "n", "base", "out")
	if err != nil {
		return nil, nil, err
	}
	return fractionPart(out.num_hi, out.num_lo), fractionPart(out.den_hi, out.den_lo), nil
}

func fractionPart(hi, lo C.uint64_t) *big.Int {
	return new(big.Int).Or(new(big.Int).Lsh(new(big.Int).SetUint64(uint64(hi)), 64), new(big.Int).SetUint64(uint64(lo)))
}

// RadicalInverse calls the C implementation of RadicalInverse; see package qmc for its input rules.
func RadicalInverse(n uint64, base uint32) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_radical_inverse(C.uint64_t(n), C.uint32_t(base), (*C.double)(out), d)
	}, "n", "base", "out")
}

// RadicalInverseF32 calls the C implementation of RadicalInverse; see package qmc for its input rules.
func RadicalInverseF32(n uint64, base uint32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_radical_inverse_f32(C.uint64_t(n), C.uint32_t(base), (*C.float)(out), d)
	}, "n", "base", "out")
}

// VanDerCorput calls the C implementation of VanDerCorput; see package qmc for its input rules.
func VanDerCorput(n uint64) float64 {
	return value(scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_van_der_corput(C.uint64_t(n), (*C.double)(out), d)
	}, "n", "out"))
}

// VanDerCorputF32 calls the C implementation of VanDerCorput; see package qmc for its input rules.
func VanDerCorputF32(n uint64) float32 {
	return value(scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_van_der_corput_f32(C.uint64_t(n), (*C.float)(out), d)
	}, "n", "out"))
}

// UnitFromU64 calls the C implementation of UnitFromU64; see package qmc for its input rules.
func UnitFromU64(x uint64) float64 {
	return value(scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_unit_from_u64(C.uint64_t(x), (*C.double)(out), d)
	}, "x", "out"))
}

// UnitFromU64F32 calls the C implementation of UnitFromU64; see package qmc for its input rules.
func UnitFromU64F32(x uint64) float32 {
	return value(scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_unit_from_u64_f32(C.uint64_t(x), (*C.float)(out), d)
	}, "x", "out"))
}

// NthPrime calls the C implementation of NthPrime; see package qmc for its input rules.
func NthPrime(j int) (uint32, error) {
	var d C.rm_qmc_error_detail
	var result C.uint32_t
	err := status(C.rm_qmc_nth_prime(C.size_t(j), &result, &d), &d, "j", "out")
	return uint32(result), err
}

// HaltonPoint calls the C implementation of HaltonPoint; see package qmc for its input rules.
func HaltonPoint(n uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_halton_point(C.uint64_t(n), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "out", "out_len")
}

// HaltonPointF32 calls the C implementation of HaltonPoint; see package qmc for its input rules.
func HaltonPointF32(n uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_halton_point_f32(C.uint64_t(n), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "out", "out_len")
}

// Mix64 calls the C implementation of Mix64; see package qmc for its input rules.
func Mix64(x uint64) uint64 {
	var d C.rm_qmc_error_detail
	var result C.uint64_t
	must(status(C.rm_qmc_mix64(C.uint64_t(x), &result, &d), &d, "x", "out"))
	return uint64(result)
}

// DimensionSeed calls the C implementation of DimensionSeed; see package qmc for its input rules.
func DimensionSeed(seed uint64, j int) uint64 {
	var d C.rm_qmc_error_detail
	var result C.uint64_t
	must(status(C.rm_qmc_dimension_seed(C.uint64_t(seed), C.size_t(j), &result, &d), &d, "seed", "j", "out"))
	return uint64(result)
}

// OwenVanDerCorput calls the C implementation of OwenVanDerCorput; see package qmc for its input rules.
func OwenVanDerCorput(n uint64, seed uint64) float64 {
	return value(scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_owen_van_der_corput(C.uint64_t(n), C.uint64_t(seed), (*C.double)(out), d)
	}, "n", "seed", "out"))
}

// OwenVanDerCorputF32 calls the C implementation of OwenVanDerCorput; see package qmc for its input rules.
func OwenVanDerCorputF32(n uint64, seed uint64) float32 {
	return value(scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_owen_van_der_corput_f32(C.uint64_t(n), C.uint64_t(seed), (*C.float)(out), d)
	}, "n", "seed", "out"))
}

// OwenScrambleU64 calls the C implementation of OwenScrambleU64; see package qmc for its input rules.
func OwenScrambleU64(x uint64, seed uint64) uint64 {
	var d C.rm_qmc_error_detail
	var result C.uint64_t
	must(status(C.rm_qmc_owen_scramble_u64(C.uint64_t(x), C.uint64_t(seed), &result, &d), &d, "x", "seed", "out"))
	return uint64(result)
}

// ScrambledRadicalInverse calls the C implementation of ScrambledRadicalInverse; see package qmc for its input rules.
func ScrambledRadicalInverse(n uint64, base uint32, seed uint64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_scrambled_radical_inverse(C.uint64_t(n), C.uint32_t(base), C.uint64_t(seed), (*C.double)(out), d)
	}, "n", "base", "seed", "out")
}

// ScrambledRadicalInverseF32 calls the C implementation of ScrambledRadicalInverse; see package qmc for its input rules.
func ScrambledRadicalInverseF32(n uint64, base uint32, seed uint64) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_scrambled_radical_inverse_f32(C.uint64_t(n), C.uint32_t(base), C.uint64_t(seed), (*C.float)(out), d)
	}, "n", "base", "seed", "out")
}

// ScrambledHaltonPoint calls the C implementation of ScrambledHaltonPoint; see package qmc for its input rules.
func ScrambledHaltonPoint(n uint64, seed uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_scrambled_halton_point(C.uint64_t(n), C.uint64_t(seed), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "seed", "out", "out_len")
}

// ScrambledHaltonPointF32 calls the C implementation of ScrambledHaltonPoint; see package qmc for its input rules.
func ScrambledHaltonPointF32(n uint64, seed uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_scrambled_halton_point_f32(C.uint64_t(n), C.uint64_t(seed), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "seed", "out", "out_len")
}

// LeapedHaltonPoint calls the C implementation of LeapedHaltonPoint; see package qmc for its input rules.
func LeapedHaltonPoint(n uint64, leap uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_leaped_halton_point(C.uint64_t(n), C.uint64_t(leap), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "leap", "out", "out_len")
}

// LeapedHaltonPointF32 calls the C implementation of LeapedHaltonPoint; see package qmc for its input rules.
func LeapedHaltonPointF32(n uint64, leap uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_leaped_halton_point_f32(C.uint64_t(n), C.uint64_t(leap), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "leap", "out", "out_len")
}

// OwenSobolPoint calls the C implementation of OwenSobolPoint; see package qmc for its input rules.
func OwenSobolPoint(n uint64, seed uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_owen_sobol_point(C.uint64_t(n), C.uint64_t(seed), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "seed", "out", "out_len")
}

// OwenSobolPointF32 calls the C implementation of OwenSobolPoint; see package qmc for its input rules.
func OwenSobolPointF32(n uint64, seed uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_owen_sobol_point_f32(C.uint64_t(n), C.uint64_t(seed), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "seed", "out", "out_len")
}

// KorobovGenerator calls the C implementation of KorobovGenerator; see package qmc for its input rules.
func KorobovGenerator(a uint64, nPoints uint64, out []uint64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_korobov_generator(C.uint64_t(a), C.uint64_t(nPoints), (*C.uint64_t)(ptr(out)), C.size_t(len(out)), &d), &d, "a", "n_points", "out", "out_len")
}

// LatticePoint calls the C implementation of LatticePoint; see package qmc for its input rules.
func LatticePoint(n uint64, nPoints uint64, generator []uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_lattice_point(C.uint64_t(n), C.uint64_t(nPoints), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "n_points", "generator", "generator_len", "out", "out_len")
}

// LatticePointF32 calls the C implementation of LatticePoint; see package qmc for its input rules.
func LatticePointF32(n uint64, nPoints uint64, generator []uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_lattice_point_f32(C.uint64_t(n), C.uint64_t(nPoints), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "n_points", "generator", "generator_len", "out", "out_len")
}

// ShiftedLatticePoint calls the C implementation of ShiftedLatticePoint; see package qmc for its input rules.
func ShiftedLatticePoint(n uint64, nPoints uint64, generator []uint64, shift []float64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_shifted_lattice_point(C.uint64_t(n), C.uint64_t(nPoints), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.double)(ptr(shift)), C.size_t(len(shift)), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len")
}

// ShiftedLatticePointF32 calls the C implementation of ShiftedLatticePoint; see package qmc for its input rules.
func ShiftedLatticePointF32(n uint64, nPoints uint64, generator []uint64, shift []float32, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_shifted_lattice_point_f32(C.uint64_t(n), C.uint64_t(nPoints), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.float)(ptr(shift)), C.size_t(len(shift)), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len")
}

// CbcGenerator calls the C implementation of CbcGenerator; see package qmc for its input rules.
func CbcGenerator(nPoints uint64, weights []float64, out []uint64, work []float64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_cbc_generator(C.uint64_t(nPoints), (*C.double)(ptr(weights)), C.size_t(len(weights)), (*C.uint64_t)(ptr(out)), C.size_t(len(out)), (*C.double)(ptr(work)), C.size_t(len(work)), (*C.double)(out), d)
	}, "n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion")
}

// CbcGeneratorF32 calls the C implementation of CbcGenerator; see package qmc for its input rules.
func CbcGeneratorF32(nPoints uint64, weights []float32, out []uint64, work []float32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_cbc_generator_f32(C.uint64_t(nPoints), (*C.float)(ptr(weights)), C.size_t(len(weights)), (*C.uint64_t)(ptr(out)), C.size_t(len(out)), (*C.float)(ptr(work)), C.size_t(len(work)), (*C.float)(out), d)
	}, "n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion")
}

// LatticeCriterion calls the C implementation of LatticeCriterion; see package qmc for its input rules.
func LatticeCriterion(nPoints uint64, generator []uint64, weights []float64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_lattice_criterion(C.uint64_t(nPoints), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.double)(ptr(weights)), C.size_t(len(weights)), (*C.double)(out), d)
	}, "n_points", "generator", "generator_len", "weights", "weights_len", "out")
}

// LatticeCriterionF32 calls the C implementation of LatticeCriterion; see package qmc for its input rules.
func LatticeCriterionF32(nPoints uint64, generator []uint64, weights []float32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_lattice_criterion_f32(C.uint64_t(nPoints), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.float)(ptr(weights)), C.size_t(len(weights)), (*C.float)(out), d)
	}, "n_points", "generator", "generator_len", "weights", "weights_len", "out")
}

// EmbeddedLatticePoint calls the C implementation of EmbeddedLatticePoint; see package qmc for its input rules.
func EmbeddedLatticePoint(i uint64, mMax uint32, generator []uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_embedded_lattice_point(C.uint64_t(i), C.uint32_t(mMax), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "i", "m_max", "generator", "generator_len", "out", "out_len")
}

// EmbeddedLatticePointF32 calls the C implementation of EmbeddedLatticePoint; see package qmc for its input rules.
func EmbeddedLatticePointF32(i uint64, mMax uint32, generator []uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_embedded_lattice_point_f32(C.uint64_t(i), C.uint32_t(mMax), (*C.uint64_t)(ptr(generator)), C.size_t(len(generator)), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "i", "m_max", "generator", "generator_len", "out", "out_len")
}

// SobolPoint calls the C implementation of SobolPoint; see package qmc for its input rules.
func SobolPoint(n uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_sobol_point(C.uint64_t(n), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "out", "out_len")
}

// SobolPointF32 calls the C implementation of SobolPoint; see package qmc for its input rules.
func SobolPointF32(n uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_sobol_point_f32(C.uint64_t(n), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "out", "out_len")
}

// SobolPointU64 calls the C implementation of SobolPointU64; see package qmc for its input rules.
func SobolPointU64(n uint64, out []uint64) error {
	var d C.rm_qmc_error_detail
	return status(C.rm_qmc_sobol_point_u64(C.uint64_t(n), (*C.uint64_t)(ptr(out)), C.size_t(len(out)), &d), &d, "n", "out", "out_len")
}

// SobolPointU64With calls the C implementation of SobolPointU64With; see package qmc for its input rules.
func SobolPointU64With[T qmc.Float](table *SobolTable[T], n uint64, out []uint64) error {
	var d C.rm_qmc_error_detail
	ctable, err := tableData(table)
	if err != nil {
		return err
	}
	return status(C.rm_qmc_sobol_point_u64_with(ctable, C.uint64_t(n), (*C.uint64_t)(ptr(out)), C.size_t(len(out)), &d), &d, "table", "n", "out", "out_len")
}

// SobolPointWith calls the C implementation of SobolPointWith; see package qmc for its input rules.
func SobolPointWith(table *SobolTable[float64], n uint64, out []float64) error {
	var d C.rm_qmc_error_detail
	ctable, err := tableData(table)
	if err != nil {
		return err
	}
	return status(C.rm_qmc_sobol_point_with(ctable, C.uint64_t(n), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "table", "n", "out", "out_len")
}

// SobolPointWithF32 calls the C implementation of SobolPointWith; see package qmc for its input rules.
func SobolPointWithF32(table *SobolTable[float32], n uint64, out []float32) error {
	var d C.rm_qmc_error_detail
	ctable, err := tableData(table)
	if err != nil {
		return err
	}
	return status(C.rm_qmc_sobol_point_with_f32(ctable, C.uint64_t(n), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "table", "n", "out", "out_len")
}

// SobolPointsWith calls the C implementation of SobolPointsWith; see package qmc for its input rules.
func SobolPointsWith(table *SobolTable[float64], start uint64, count int, out []float64) error {
	var d C.rm_qmc_error_detail
	ctable, err := tableData(table)
	if err != nil {
		return err
	}
	if count < 0 {
		return &qmc.InvalidInputError{Name: "count", Reason: "count times dimension must fit in usize"}
	}
	return status(C.rm_qmc_sobol_points_with(ctable, C.uint64_t(start), C.size_t(count), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d, "table", "start", "count", "out", "out_len")
}

// SobolPointsWithF32 calls the C implementation of SobolPointsWith; see package qmc for its input rules.
func SobolPointsWithF32(table *SobolTable[float32], start uint64, count int, out []float32) error {
	var d C.rm_qmc_error_detail
	ctable, err := tableData(table)
	if err != nil {
		return err
	}
	if count < 0 {
		return &qmc.InvalidInputError{Name: "count", Reason: "count times dimension must fit in usize"}
	}
	return status(C.rm_qmc_sobol_points_with_f32(ctable, C.uint64_t(start), C.size_t(count), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "table", "start", "count", "out", "out_len")
}

// L2StarDiscrepancySquared calls the C implementation of L2StarDiscrepancySquared; see package qmc for its input rules.
func L2StarDiscrepancySquared(points []float64, dim int) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_l2_star_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(out), d)
	}, "points", "points_len", "dim", "out")
}

// L2StarDiscrepancySquaredF32 calls the C implementation of L2StarDiscrepancySquared; see package qmc for its input rules.
func L2StarDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_l2_star_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(out), d)
	}, "points", "points_len", "dim", "out")
}

// CenteredDiscrepancySquared calls the C implementation of CenteredDiscrepancySquared; see package qmc for its input rules.
func CenteredDiscrepancySquared(points []float64, dim int) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_centered_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(out), d)
	}, "points", "points_len", "dim", "out")
}

// CenteredDiscrepancySquaredF32 calls the C implementation of CenteredDiscrepancySquared; see package qmc for its input rules.
func CenteredDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_centered_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(out), d)
	}, "points", "points_len", "dim", "out")
}

// WrapAroundDiscrepancySquared calls the C implementation of WrapAroundDiscrepancySquared; see package qmc for its input rules.
func WrapAroundDiscrepancySquared(points []float64, dim int) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_wrap_around_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(out), d)
	}, "points", "points_len", "dim", "out")
}

// WrapAroundDiscrepancySquaredF32 calls the C implementation of WrapAroundDiscrepancySquared; see package qmc for its input rules.
func WrapAroundDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_wrap_around_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(out), d)
	}, "points", "points_len", "dim", "out")
}

// MixtureDiscrepancySquared calls the C implementation of MixtureDiscrepancySquared; see package qmc for its input rules.
func MixtureDiscrepancySquared(points []float64, dim int) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_mixture_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(out), d)
	}, "points", "points_len", "dim", "out")
}

// MixtureDiscrepancySquaredF32 calls the C implementation of MixtureDiscrepancySquared; see package qmc for its input rules.
func MixtureDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_mixture_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(out), d)
	}, "points", "points_len", "dim", "out")
}

// SymmetricDiscrepancySquared calls the C implementation of SymmetricDiscrepancySquared; see package qmc for its input rules.
func SymmetricDiscrepancySquared(points []float64, dim int) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_symmetric_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(out), d)
	}, "points", "points_len", "dim", "out")
}

// SymmetricDiscrepancySquaredF32 calls the C implementation of SymmetricDiscrepancySquared; see package qmc for its input rules.
func SymmetricDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_symmetric_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(out), d)
	}, "points", "points_len", "dim", "out")
}

// UnanchoredDiscrepancySquared calls the C implementation of UnanchoredDiscrepancySquared; see package qmc for its input rules.
func UnanchoredDiscrepancySquared(points []float64, dim int) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_unanchored_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(out), d)
	}, "points", "points_len", "dim", "out")
}

// UnanchoredDiscrepancySquaredF32 calls the C implementation of UnanchoredDiscrepancySquared; see package qmc for its input rules.
func UnanchoredDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_unanchored_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(out), d)
	}, "points", "points_len", "dim", "out")
}

// WeightedL2StarDiscrepancySquared calls the C implementation of WeightedL2StarDiscrepancySquared; see package qmc for its input rules.
func WeightedL2StarDiscrepancySquared(points []float64, dim int, weights []float64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_weighted_l2_star_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(ptr(weights)), C.size_t(len(weights)), (*C.double)(out), d)
	}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// WeightedL2StarDiscrepancySquaredF32 calls the C implementation of WeightedL2StarDiscrepancySquared; see package qmc for its input rules.
func WeightedL2StarDiscrepancySquaredF32(points []float32, dim int, weights []float32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_weighted_l2_star_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(ptr(weights)), C.size_t(len(weights)), (*C.float)(out), d)
	}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// WeightedCenteredDiscrepancySquared calls the C implementation of WeightedCenteredDiscrepancySquared; see package qmc for its input rules.
func WeightedCenteredDiscrepancySquared(points []float64, dim int, weights []float64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_weighted_centered_discrepancy_squared((*C.double)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.double)(ptr(weights)), C.size_t(len(weights)), (*C.double)(out), d)
	}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// WeightedCenteredDiscrepancySquaredF32 calls the C implementation of WeightedCenteredDiscrepancySquared; see package qmc for its input rules.
func WeightedCenteredDiscrepancySquaredF32(points []float32, dim int, weights []float32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_weighted_centered_discrepancy_squared_f32((*C.float)(ptr(points)), C.size_t(len(points)), dimension(dim), (*C.float)(ptr(weights)), C.size_t(len(weights)), (*C.float)(out), d)
	}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// StarDiscrepancy1d calls the C implementation of StarDiscrepancy1d; see package qmc for its input rules.
func StarDiscrepancy1d(points []float64, work []float64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_star_discrepancy_1d((*C.double)(ptr(points)), C.size_t(len(points)), (*C.double)(ptr(work)), C.size_t(len(work)), (*C.double)(out), d)
	}, "points", "points_len", "work", "work_len", "out")
}

// StarDiscrepancy1dF32 calls the C implementation of StarDiscrepancy1d; see package qmc for its input rules.
func StarDiscrepancy1dF32(points []float32, work []float32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_star_discrepancy_1d_f32((*C.float)(ptr(points)), C.size_t(len(points)), (*C.float)(ptr(work)), C.size_t(len(work)), (*C.float)(out), d)
	}, "points", "points_len", "work", "work_len", "out")
}

// StarDiscrepancy2d calls the C implementation of StarDiscrepancy2d; see package qmc for its input rules.
func StarDiscrepancy2d(points []float64, work []float64) (float64, error) {
	return scalar[float64](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_star_discrepancy_2d((*C.double)(ptr(points)), C.size_t(len(points)), (*C.double)(ptr(work)), C.size_t(len(work)), (*C.double)(out), d)
	}, "points", "points_len", "work", "work_len", "out")
}

// StarDiscrepancy2dF32 calls the C implementation of StarDiscrepancy2d; see package qmc for its input rules.
func StarDiscrepancy2dF32(points []float32, work []float32) (float32, error) {
	return scalar[float32](func(out unsafe.Pointer, d *C.rm_qmc_error_detail) C.int32_t {
		return C.rm_qmc_star_discrepancy_2d_f32((*C.float)(ptr(points)), C.size_t(len(points)), (*C.float)(ptr(work)), C.size_t(len(work)), (*C.float)(out), d)
	}, "points", "points_len", "work", "work_len", "out")
}
