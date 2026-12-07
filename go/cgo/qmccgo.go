//go:build cgo

package qmccgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_qmc_capi.a -ldl -lpthread -lm
#include "ricemath_qmc.h"
// Each shape casts to the exact function signature declared in the header.
// cg_ptr names void * so Go code needs no direct import of package unsafe.
typedef void *cg_ptr;
typedef struct { uint64_t u0,u1,u2,u3,u4; cg_ptr p0,p1,p2; } cg_args;
#define CG_PAIR(K,PARAMS,ARGS) case K: { typedef double real; return ((int32_t (*) PARAMS)fn) ARGS; } case K+1: { typedef float real; return ((int32_t (*) PARAMS)fn) ARGS; }
static int32_t cg_call(cg_ptr fn, int shape, uint64_t u0,uint64_t u1,uint64_t u2,uint64_t u3,uint64_t u4,cg_ptr p0,cg_ptr p1,cg_ptr p2,cg_ptr result,rm_qmc_error_detail *d) {
 cg_args a={u0,u1,u2,u3,u4,p0,p1,p2};
 switch(shape) {
 CG_PAIR(0,(uint64_t,uint32_t,real *,rm_qmc_error_detail *),((uint64_t)a.u0,(uint32_t)a.u1,result,d))
 CG_PAIR(2,(uint64_t,real *,rm_qmc_error_detail *),((uint64_t)a.u0,result,d))
 case 4: return ((int32_t (*)(size_t,uint32_t *,rm_qmc_error_detail *))fn)((size_t)a.u0,result,d);
 CG_PAIR(5,(uint64_t,real *,size_t,rm_qmc_error_detail *),((uint64_t)a.u0,a.p0,(size_t)a.u1,d))
 case 7: return ((int32_t (*)(uint64_t,uint64_t *,rm_qmc_error_detail *))fn)((uint64_t)a.u0,result,d);
 case 8: return ((int32_t (*)(uint64_t,size_t,uint64_t *,rm_qmc_error_detail *))fn)((uint64_t)a.u0,(size_t)a.u1,result,d);
 CG_PAIR(9,(uint64_t,uint64_t,real *,rm_qmc_error_detail *),((uint64_t)a.u0,(uint64_t)a.u1,result,d))
 case 11: return ((int32_t (*)(uint64_t,uint64_t,uint64_t *,rm_qmc_error_detail *))fn)((uint64_t)a.u0,(uint64_t)a.u1,result,d);
 CG_PAIR(12,(uint64_t,uint32_t,uint64_t,real *,rm_qmc_error_detail *),((uint64_t)a.u0,(uint32_t)a.u1,(uint64_t)a.u2,result,d))
 CG_PAIR(14,(uint64_t,uint64_t,real *,size_t,rm_qmc_error_detail *),((uint64_t)a.u0,(uint64_t)a.u1,a.p0,(size_t)a.u2,d))
 case 16: return ((int32_t (*)(uint64_t,uint64_t,uint64_t *,size_t,rm_qmc_error_detail *))fn)((uint64_t)a.u0,(uint64_t)a.u1,a.p0,(size_t)a.u2,d);
 CG_PAIR(17,(uint64_t,uint64_t,const uint64_t *,size_t,real *,size_t,rm_qmc_error_detail *),((uint64_t)a.u0,(uint64_t)a.u1,a.p0,(size_t)a.u2,a.p1,(size_t)a.u3,d))
 CG_PAIR(19,(uint64_t,uint64_t,const uint64_t *,size_t,const real *,size_t,real *,size_t,rm_qmc_error_detail *),((uint64_t)a.u0,(uint64_t)a.u1,a.p0,(size_t)a.u2,a.p1,(size_t)a.u3,a.p2,(size_t)a.u4,d))
 CG_PAIR(21,(uint64_t,const real *,size_t,uint64_t *,size_t,real *,size_t,real *,rm_qmc_error_detail *),((uint64_t)a.u0,a.p0,(size_t)a.u1,a.p1,(size_t)a.u2,a.p2,(size_t)a.u3,result,d))
 CG_PAIR(23,(uint64_t,const uint64_t *,size_t,const real *,size_t,real *,rm_qmc_error_detail *),((uint64_t)a.u0,a.p0,(size_t)a.u1,a.p1,(size_t)a.u2,result,d))
 CG_PAIR(25,(uint64_t,uint32_t,const uint64_t *,size_t,real *,size_t,rm_qmc_error_detail *),((uint64_t)a.u0,(uint32_t)a.u1,a.p0,(size_t)a.u2,a.p1,(size_t)a.u3,d))
 case 27: return ((int32_t (*)(uint64_t,uint64_t *,size_t,rm_qmc_error_detail *))fn)((uint64_t)a.u0,a.p0,(size_t)a.u1,d);
 CG_PAIR(28,(const real *,size_t,size_t,real *,rm_qmc_error_detail *),(a.p0,(size_t)a.u0,(size_t)a.u1,result,d))
 CG_PAIR(30,(const real *,size_t,size_t,const real *,size_t,real *,rm_qmc_error_detail *),(a.p0,(size_t)a.u0,(size_t)a.u1,a.p1,(size_t)a.u2,result,d))
 CG_PAIR(32,(const real *,size_t,real *,size_t,real *,rm_qmc_error_detail *),(a.p0,(size_t)a.u0,a.p1,(size_t)a.u1,result,d))
 CG_PAIR(34,(uint64_t,size_t,real *,size_t,rm_qmc_error_detail *),((uint64_t)a.u0,(size_t)a.u1,a.p0,(size_t)a.u2,d))
 default: return RM_QMC_UNKNOWN_ERROR;
 }
}
*/
import "C"

import (
	"fmt"
	"math/big"

	qmc "github.com/ricemath/ricemath-qmc-rust/go"
)

// ptr supplies non-null storage for empty slices; C checks lengths itself.
func ptr[T any](s []T) C.cg_ptr {
	if len(s) == 0 {
		return C.cg_ptr(new(T))
	}
	return C.cg_ptr(&s[0])
}

func numeric[T interface{ qmc.Float | uint64 | uint32 }](fn C.cg_ptr, shape C.int, a C.cg_args, names ...string) (T, error) {
	var result T
	err := run(fn, shape, a, C.cg_ptr(&result), names...)
	return result, err
}

func point(fn C.cg_ptr, shape C.int, a C.cg_args, names ...string) error {
	return run(fn, shape, a, nil, names...)
}

func run(fn C.cg_ptr, shape C.int, a C.cg_args, result C.cg_ptr, names ...string) error {
	var detail C.rm_qmc_error_detail
	return status(C.cg_call(fn, shape, a.u0, a.u1, a.u2, a.u3, a.u4, a.p0, a.p1, a.p2, result, &detail), &detail, names...)
}

func value[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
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

// SobolTable owns immutable C directions for up to 64 dimensions. Construct before use.
type SobolTable[T qmc.Float] struct {
	data *C.rm_qmc_sobol_table
	dim  int
}

// NewSobolTable creates a caller-owned C table for the requested dimension.
func NewSobolTable[T qmc.Float](dim int) (*SobolTable[T], error) {
	var d C.rm_qmc_error_detail
	table := &SobolTable[T]{data: new(C.rm_qmc_sobol_table), dim: dim}
	err := status(C.rm_qmc_sobol_table_init(C.size_t(dim), table.data, &d), &d, "dim", "out")
	if err != nil {
		return nil, err
	}
	return table, nil
}

func tableData[T qmc.Float](table *SobolTable[T]) (*C.rm_qmc_sobol_table, error) {
	if table == nil || table.data == nil {
		return nil, &qmc.InvalidInputError{Name: "table", Reason: "construct with NewSobolTable"}
	}
	return table.data, nil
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

// RadicalInverse calls Rust through C; input rules match qmc.
func RadicalInverse(n uint64, base uint32) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_radical_inverse), 0, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(base)}, "n", "base", "out")
}

// RadicalInverseF32 calls Rust through C; input rules match qmc.
func RadicalInverseF32(n uint64, base uint32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_radical_inverse_f32), 1, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(base)}, "n", "base", "out")
}

// VanDerCorput calls Rust through C; input rules match qmc.
func VanDerCorput(n uint64) float64 {
	return value(numeric[float64](C.cg_ptr(C.rm_qmc_van_der_corput), 2, C.cg_args{u0: C.uint64_t(n)}, "n", "out"))
}

// VanDerCorputF32 calls Rust through C; input rules match qmc.
func VanDerCorputF32(n uint64) float32 {
	return value(numeric[float32](C.cg_ptr(C.rm_qmc_van_der_corput_f32), 3, C.cg_args{u0: C.uint64_t(n)}, "n", "out"))
}

// UnitFromU64 calls Rust through C; input rules match qmc.
func UnitFromU64(x uint64) float64 {
	return value(numeric[float64](C.cg_ptr(C.rm_qmc_unit_from_u64), 2, C.cg_args{u0: C.uint64_t(x)}, "x", "out"))
}

// UnitFromU64F32 calls Rust through C; input rules match qmc.
func UnitFromU64F32(x uint64) float32 {
	return value(numeric[float32](C.cg_ptr(C.rm_qmc_unit_from_u64_f32), 3, C.cg_args{u0: C.uint64_t(x)}, "x", "out"))
}

// NthPrime calls Rust through C; input rules match qmc.
func NthPrime(j int) (uint32, error) {
	return numeric[uint32](C.cg_ptr(C.rm_qmc_nth_prime), 4, C.cg_args{u0: C.uint64_t(j)}, "j", "out")
}

// HaltonPoint calls Rust through C; input rules match qmc.
func HaltonPoint(n uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_halton_point), 5, C.cg_args{u0: C.uint64_t(n), p0: ptr(out), u1: C.uint64_t(len(out))}, "n", "out", "out_len")
}

// HaltonPointF32 calls Rust through C; input rules match qmc.
func HaltonPointF32(n uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_halton_point_f32), 6, C.cg_args{u0: C.uint64_t(n), p0: ptr(out), u1: C.uint64_t(len(out))}, "n", "out", "out_len")
}

// Mix64 calls Rust through C; input rules match qmc.
func Mix64(x uint64) uint64 {
	return value(numeric[uint64](C.cg_ptr(C.rm_qmc_mix64), 7, C.cg_args{u0: C.uint64_t(x)}, "x", "out"))
}

// DimensionSeed calls Rust through C; input rules match qmc.
func DimensionSeed(seed uint64, j int) uint64 {
	return value(numeric[uint64](C.cg_ptr(C.rm_qmc_dimension_seed), 8, C.cg_args{u0: C.uint64_t(seed), u1: C.uint64_t(j)}, "seed", "j", "out"))
}

// OwenVanDerCorput calls Rust through C; input rules match qmc.
func OwenVanDerCorput(n, seed uint64) float64 {
	return value(numeric[float64](C.cg_ptr(C.rm_qmc_owen_van_der_corput), 9, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(seed)}, "n", "seed", "out"))
}

// OwenVanDerCorputF32 calls Rust through C; input rules match qmc.
func OwenVanDerCorputF32(n, seed uint64) float32 {
	return value(numeric[float32](C.cg_ptr(C.rm_qmc_owen_van_der_corput_f32), 10, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(seed)}, "n", "seed", "out"))
}

// OwenScrambleU64 calls Rust through C; input rules match qmc.
func OwenScrambleU64(x, seed uint64) uint64 {
	return value(numeric[uint64](C.cg_ptr(C.rm_qmc_owen_scramble_u64), 11, C.cg_args{u0: C.uint64_t(x), u1: C.uint64_t(seed)}, "x", "seed", "out"))
}

// ScrambledRadicalInverse calls Rust through C; input rules match qmc.
func ScrambledRadicalInverse(n uint64, base uint32, seed uint64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_scrambled_radical_inverse), 12, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(base), u2: C.uint64_t(seed)}, "n", "base", "seed", "out")
}

// ScrambledRadicalInverseF32 calls Rust through C; input rules match qmc.
func ScrambledRadicalInverseF32(n uint64, base uint32, seed uint64) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_scrambled_radical_inverse_f32), 13, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(base), u2: C.uint64_t(seed)}, "n", "base", "seed", "out")
}

// ScrambledHaltonPoint calls Rust through C; input rules match qmc.
func ScrambledHaltonPoint(n, seed uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_scrambled_halton_point), 14, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(seed), p0: ptr(out), u2: C.uint64_t(len(out))}, "n", "seed", "out", "out_len")
}

// ScrambledHaltonPointF32 calls Rust through C; input rules match qmc.
func ScrambledHaltonPointF32(n, seed uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_scrambled_halton_point_f32), 15, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(seed), p0: ptr(out), u2: C.uint64_t(len(out))}, "n", "seed", "out", "out_len")
}

// LeapedHaltonPoint calls Rust through C; input rules match qmc.
func LeapedHaltonPoint(n, leap uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_leaped_halton_point), 14, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(leap), p0: ptr(out), u2: C.uint64_t(len(out))}, "n", "leap", "out", "out_len")
}

// LeapedHaltonPointF32 calls Rust through C; input rules match qmc.
func LeapedHaltonPointF32(n, leap uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_leaped_halton_point_f32), 15, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(leap), p0: ptr(out), u2: C.uint64_t(len(out))}, "n", "leap", "out", "out_len")
}

// OwenSobolPoint calls Rust through C; input rules match qmc.
func OwenSobolPoint(n, seed uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_owen_sobol_point), 14, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(seed), p0: ptr(out), u2: C.uint64_t(len(out))}, "n", "seed", "out", "out_len")
}

// OwenSobolPointF32 calls Rust through C; input rules match qmc.
func OwenSobolPointF32(n, seed uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_owen_sobol_point_f32), 15, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(seed), p0: ptr(out), u2: C.uint64_t(len(out))}, "n", "seed", "out", "out_len")
}

// KorobovGenerator calls Rust through C; input rules match qmc.
func KorobovGenerator(a, nPoints uint64, out []uint64) error {
	return point(C.cg_ptr(C.rm_qmc_korobov_generator), 16, C.cg_args{u0: C.uint64_t(a), u1: C.uint64_t(nPoints), p0: ptr(out), u2: C.uint64_t(len(out))}, "a", "n_points", "out", "out_len")
}

// LatticePoint calls Rust through C; input rules match qmc.
func LatticePoint(n, nPoints uint64, generator []uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_lattice_point), 17, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(nPoints), p0: ptr(generator), u2: C.uint64_t(len(generator)), p1: ptr(out), u3: C.uint64_t(len(out))}, "n", "n_points", "generator", "generator_len", "out", "out_len")
}

// LatticePointF32 calls Rust through C; input rules match qmc.
func LatticePointF32(n, nPoints uint64, generator []uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_lattice_point_f32), 18, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(nPoints), p0: ptr(generator), u2: C.uint64_t(len(generator)), p1: ptr(out), u3: C.uint64_t(len(out))}, "n", "n_points", "generator", "generator_len", "out", "out_len")
}

// ShiftedLatticePoint calls Rust through C; input rules match qmc.
func ShiftedLatticePoint(n, nPoints uint64, generator []uint64, shift, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_shifted_lattice_point), 19, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(nPoints), p0: ptr(generator), u2: C.uint64_t(len(generator)), p1: ptr(shift), u3: C.uint64_t(len(shift)), p2: ptr(out), u4: C.uint64_t(len(out))}, "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len")
}

// ShiftedLatticePointF32 calls Rust through C; input rules match qmc.
func ShiftedLatticePointF32(n, nPoints uint64, generator []uint64, shift, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_shifted_lattice_point_f32), 20, C.cg_args{u0: C.uint64_t(n), u1: C.uint64_t(nPoints), p0: ptr(generator), u2: C.uint64_t(len(generator)), p1: ptr(shift), u3: C.uint64_t(len(shift)), p2: ptr(out), u4: C.uint64_t(len(out))}, "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len")
}

// CbcGenerator calls Rust through C; input rules match qmc.
func CbcGenerator(nPoints uint64, weights []float64, out []uint64, work []float64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_cbc_generator), 21, C.cg_args{u0: C.uint64_t(nPoints), p0: ptr(weights), u1: C.uint64_t(len(weights)), p1: ptr(out), u2: C.uint64_t(len(out)), p2: ptr(work), u3: C.uint64_t(len(work))}, "n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion")
}

// CbcGeneratorF32 calls Rust through C; input rules match qmc.
func CbcGeneratorF32(nPoints uint64, weights []float32, out []uint64, work []float32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_cbc_generator_f32), 22, C.cg_args{u0: C.uint64_t(nPoints), p0: ptr(weights), u1: C.uint64_t(len(weights)), p1: ptr(out), u2: C.uint64_t(len(out)), p2: ptr(work), u3: C.uint64_t(len(work))}, "n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion")
}

// LatticeCriterion calls Rust through C; input rules match qmc.
func LatticeCriterion(nPoints uint64, generator []uint64, weights []float64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_lattice_criterion), 23, C.cg_args{u0: C.uint64_t(nPoints), p0: ptr(generator), u1: C.uint64_t(len(generator)), p1: ptr(weights), u2: C.uint64_t(len(weights))}, "n_points", "generator", "generator_len", "weights", "weights_len", "out")
}

// LatticeCriterionF32 calls Rust through C; input rules match qmc.
func LatticeCriterionF32(nPoints uint64, generator []uint64, weights []float32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_lattice_criterion_f32), 24, C.cg_args{u0: C.uint64_t(nPoints), p0: ptr(generator), u1: C.uint64_t(len(generator)), p1: ptr(weights), u2: C.uint64_t(len(weights))}, "n_points", "generator", "generator_len", "weights", "weights_len", "out")
}

// EmbeddedLatticePoint calls Rust through C; input rules match qmc.
func EmbeddedLatticePoint(i uint64, mMax uint32, generator []uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_embedded_lattice_point), 25, C.cg_args{u0: C.uint64_t(i), u1: C.uint64_t(mMax), p0: ptr(generator), u2: C.uint64_t(len(generator)), p1: ptr(out), u3: C.uint64_t(len(out))}, "i", "m_max", "generator", "generator_len", "out", "out_len")
}

// EmbeddedLatticePointF32 calls Rust through C; input rules match qmc.
func EmbeddedLatticePointF32(i uint64, mMax uint32, generator []uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_embedded_lattice_point_f32), 26, C.cg_args{u0: C.uint64_t(i), u1: C.uint64_t(mMax), p0: ptr(generator), u2: C.uint64_t(len(generator)), p1: ptr(out), u3: C.uint64_t(len(out))}, "i", "m_max", "generator", "generator_len", "out", "out_len")
}

// SobolPoint calls Rust through C; input rules match qmc.
func SobolPoint(n uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_sobol_point), 5, C.cg_args{u0: C.uint64_t(n), p0: ptr(out), u1: C.uint64_t(len(out))}, "n", "out", "out_len")
}

// SobolPointF32 calls Rust through C; input rules match qmc.
func SobolPointF32(n uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_sobol_point_f32), 6, C.cg_args{u0: C.uint64_t(n), p0: ptr(out), u1: C.uint64_t(len(out))}, "n", "out", "out_len")
}

// SobolPointU64 calls Rust through C; input rules match qmc.
func SobolPointU64(n uint64, out []uint64) error {
	return point(C.cg_ptr(C.rm_qmc_sobol_point_u64), 27, C.cg_args{u0: C.uint64_t(n), p0: ptr(out), u1: C.uint64_t(len(out))}, "n", "out", "out_len")
}

// L2StarDiscrepancySquared calls Rust through C; input rules match qmc.
func L2StarDiscrepancySquared(points []float64, dim int) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_l2_star_discrepancy_squared), 28, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// L2StarDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func L2StarDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_l2_star_discrepancy_squared_f32), 29, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// CenteredDiscrepancySquared calls Rust through C; input rules match qmc.
func CenteredDiscrepancySquared(points []float64, dim int) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_centered_discrepancy_squared), 28, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// CenteredDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func CenteredDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_centered_discrepancy_squared_f32), 29, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// WrapAroundDiscrepancySquared calls Rust through C; input rules match qmc.
func WrapAroundDiscrepancySquared(points []float64, dim int) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_wrap_around_discrepancy_squared), 28, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// WrapAroundDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func WrapAroundDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_wrap_around_discrepancy_squared_f32), 29, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// MixtureDiscrepancySquared calls Rust through C; input rules match qmc.
func MixtureDiscrepancySquared(points []float64, dim int) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_mixture_discrepancy_squared), 28, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// MixtureDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func MixtureDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_mixture_discrepancy_squared_f32), 29, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// SymmetricDiscrepancySquared calls Rust through C; input rules match qmc.
func SymmetricDiscrepancySquared(points []float64, dim int) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_symmetric_discrepancy_squared), 28, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// SymmetricDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func SymmetricDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_symmetric_discrepancy_squared_f32), 29, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// UnanchoredDiscrepancySquared calls Rust through C; input rules match qmc.
func UnanchoredDiscrepancySquared(points []float64, dim int) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_unanchored_discrepancy_squared), 28, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// UnanchoredDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func UnanchoredDiscrepancySquaredF32(points []float32, dim int) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_unanchored_discrepancy_squared_f32), 29, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0))}, "points", "points_len", "dim", "out")
}

// WeightedL2StarDiscrepancySquared calls Rust through C; input rules match qmc.
func WeightedL2StarDiscrepancySquared(points []float64, dim int, weights []float64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_weighted_l2_star_discrepancy_squared), 30, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0)), p1: ptr(weights), u2: C.uint64_t(len(weights))}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// WeightedL2StarDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func WeightedL2StarDiscrepancySquaredF32(points []float32, dim int, weights []float32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_weighted_l2_star_discrepancy_squared_f32), 31, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0)), p1: ptr(weights), u2: C.uint64_t(len(weights))}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// WeightedCenteredDiscrepancySquared calls Rust through C; input rules match qmc.
func WeightedCenteredDiscrepancySquared(points []float64, dim int, weights []float64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_weighted_centered_discrepancy_squared), 30, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0)), p1: ptr(weights), u2: C.uint64_t(len(weights))}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// WeightedCenteredDiscrepancySquaredF32 calls Rust through C; input rules match qmc.
func WeightedCenteredDiscrepancySquaredF32(points []float32, dim int, weights []float32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_weighted_centered_discrepancy_squared_f32), 31, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), u1: C.uint64_t(max(dim, 0)), p1: ptr(weights), u2: C.uint64_t(len(weights))}, "points", "points_len", "dim", "weights", "weights_len", "out")
}

// StarDiscrepancy1d calls Rust through C; input rules match qmc.
func StarDiscrepancy1d(points, work []float64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_star_discrepancy_1d), 32, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), p1: ptr(work), u1: C.uint64_t(len(work))}, "points", "points_len", "work", "work_len", "out")
}

// StarDiscrepancy1dF32 calls Rust through C; input rules match qmc.
func StarDiscrepancy1dF32(points, work []float32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_star_discrepancy_1d_f32), 33, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), p1: ptr(work), u1: C.uint64_t(len(work))}, "points", "points_len", "work", "work_len", "out")
}

// StarDiscrepancy2d calls Rust through C; input rules match qmc.
func StarDiscrepancy2d(points, work []float64) (float64, error) {
	return numeric[float64](C.cg_ptr(C.rm_qmc_star_discrepancy_2d), 32, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), p1: ptr(work), u1: C.uint64_t(len(work))}, "points", "points_len", "work", "work_len", "out")
}

// StarDiscrepancy2dF32 calls Rust through C; input rules match qmc.
func StarDiscrepancy2dF32(points, work []float32) (float32, error) {
	return numeric[float32](C.cg_ptr(C.rm_qmc_star_discrepancy_2d_f32), 33, C.cg_args{p0: ptr(points), u0: C.uint64_t(len(points)), p1: ptr(work), u1: C.uint64_t(len(work))}, "points", "points_len", "work", "work_len", "out")
}

// HammersleyPoint calls the C Hammersley point function.
func HammersleyPoint(i, nPoints uint64, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_hammersley_point), 14, C.cg_args{u0: C.uint64_t(i), u1: C.uint64_t(nPoints), p0: ptr(out), u2: C.uint64_t(len(out))}, "i", "n_points", "out", "out_len")
}

// HammersleyPointF32 calls the C float32 Hammersley point function.
func HammersleyPointF32(i, nPoints uint64, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_hammersley_point_f32), 15, C.cg_args{u0: C.uint64_t(i), u1: C.uint64_t(nPoints), p0: ptr(out), u2: C.uint64_t(len(out))}, "i", "n_points", "out", "out_len")
}

// HaltonPoints fills a Halton batch through C.
func HaltonPoints(start uint64, dim int, out []float64) error {
	return point(C.cg_ptr(C.rm_qmc_halton_points), 34, C.cg_args{u0: C.uint64_t(start), u1: C.uint64_t(max(dim, 0)), p0: ptr(out), u2: C.uint64_t(len(out))}, "start", "dim", "out", "out_len")
}

// HaltonPointsF32 fills a float32 Halton batch through C.
func HaltonPointsF32(start uint64, dim int, out []float32) error {
	return point(C.cg_ptr(C.rm_qmc_halton_points_f32), 35, C.cg_args{u0: C.uint64_t(start), u1: C.uint64_t(max(dim, 0)), p0: ptr(out), u2: C.uint64_t(len(out))}, "start", "dim", "out", "out_len")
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
	if count < 0 || count > int(^uint(0)>>1)/table.dim {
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
	if count < 0 || count > int(^uint(0)>>1)/table.dim {
		return &qmc.InvalidInputError{Name: "count", Reason: "count times dimension must fit in usize"}
	}
	return status(C.rm_qmc_sobol_points_with_f32(ctable, C.uint64_t(start), C.size_t(count), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d, "table", "start", "count", "out", "out_len")
}
