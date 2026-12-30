package qmc

import "slices"

// Every product that feeds a sum is written T(x*y) + z, so no platform fuses it.

// WeightedL2StarDiscrepancySquared returns the square of the product-weighted
// L2-star discrepancy of row-major points (a dimensionless value).
//
// It computes (prod(1+g/3) - (2/n)*s1) + s2/(n*n), with f(x,g) = 1+g*(1-x*x)/2
// and h(a,b,g) = 1+g*(1-max(a,b)); s1 sums the coordinate products of f over the
// points, s2 the products of h over all ordered pairs, all in index order.
// Point i is points[i*dim:(i+1)*dim]; coordinates lie in [0, 1]; weights are
// finite and not negative. Work is n*n*dim and the roundoff can give a small
// negative square.
//
// Errors: *InvalidInputError "dim" (dim < 1), then "points" (length not a
// positive multiple of dim, NaN or a coordinate outside [0, 1]); then
// *LengthMismatchError "weights" (length not dim); then *InvalidInputError
// "weights" (not finite or negative).
func WeightedL2StarDiscrepancySquared[T Float](points []T, dim int, weights []T) (T, error) {
	return weightedDiscrepancy(points, dim, weights, false)
}

// WeightedCenteredDiscrepancySquared returns the square of the product-weighted
// centered L2 discrepancy of row-major points (a dimensionless value).
//
// It uses the order of WeightedL2StarDiscrepancySquared with prod(1+g/12),
// u = |x-1/2|, f(x,g) = 1+g*(u/2-u*u/2) and
// h(a,b,g) = 1+g*(|a-1/2|/2+|b-1/2|/2-|a-b|/2).
//
// Errors: the same as WeightedL2StarDiscrepancySquared.
func WeightedCenteredDiscrepancySquared[T Float](points []T, dim int, weights []T) (T, error) {
	return weightedDiscrepancy(points, dim, weights, true)
}

func weightedDiscrepancy[T Float](points []T, dim int, weights []T, centered bool) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := T(count)
	if len(weights) != dim {
		return 0, &LengthMismatchError{Name: "weights", Expected: dim, Got: len(weights)}
	}
	for _, g := range weights {
		if !isFinite(g) || g < 0 {
			return 0, &InvalidInputError{Name: "weights", Reason: "must be finite and nonnegative"}
		}
	}
	two := fromF64[T](2)
	divisor := 3.0
	if centered {
		divisor = 12
	}
	t1 := T(1)
	for _, g := range weights {
		t1 *= 1 + g/fromF64[T](divisor)
	}
	s1 := weightedS1(points, dim, weights, centered, two)
	s2 := weightedS2(points, dim, weights, centered, two)
	value := (t1 - T((two/n)*s1)) + s2/(n*n)
	if !isFinite(value) {
		return 0, &InvalidInputError{Name: "weights", Reason: "the result overflows"}
	}
	return value, nil
}

func weightedS1[T Float](points []T, dim int, weights []T, centered bool, two T) T {
	s1 := T(0)
	for i := 0; i+dim <= len(points); i += dim {
		prod := T(1)
		for k, g := range weights {
			x := points[i+k]
			u := abs(x - 0.5)
			var f T
			if centered {
				f = u/two - T(u*u)/two
			} else {
				f = (1 - T(x*x)) / two
			}
			prod *= 1 + T(g*f)
		}
		s1 += prod
	}
	return s1
}

func weightedS2[T Float](points []T, dim int, weights []T, centered bool, two T) T {
	s2 := T(0)
	for i := 0; i+dim <= len(points); i += dim {
		for j := 0; j+dim <= len(points); j += dim {
			prod := T(1)
			for k, g := range weights {
				a, b := points[i+k], points[j+k]
				var h T
				if centered {
					h = abs(a-0.5)/two + abs(b-0.5)/two - abs(a-b)/two
				} else {
					h = 1 - maxOf(a, b)
				}
				prod *= 1 + T(g*h)
			}
			s2 += prod
		}
	}
	return s2
}

// maxOf returns the larger value; equal values give a.
func maxOf[T Float](a, b T) T {
	if a >= b {
		return a
	}
	return b
}

// minOf returns the smaller value; equal values give a.
func minOf[T Float](a, b T) T {
	if a <= b {
		return a
	}
	return b
}

// SymmetricDiscrepancySquared returns the square of the symmetric L2
// discrepancy of row-major points in [0, 1] (a dimensionless value).
//
// With f(x) = 1+2*x-2*x*x and g(a,b) = 1-|a-b| it computes
// ((4/3)^dim - (2/n)*s1) + (2^dim/(n*n))*s2, where s1 sums the coordinate
// products of f and s2 those of g over all ordered pairs. Powers use repeated
// multiplication from one. Work is n*n*dim. The roundoff can give a small
// negative square.
//
// Errors: *InvalidInputError "dim" (dim < 1), then "points" (length not a
// positive multiple of dim), then "points" (NaN or a coordinate outside [0, 1]).
func SymmetricDiscrepancySquared[T Float](points []T, dim int) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := T(count)
	two := fromF64[T](2)
	t1 := productFromOne(fromF64[T](4.0/3.0), dim)
	c2 := productFromOne(two, dim)
	s1, s2 := termSums(points, dim,
		func(x T) T { return 1 + T(two*x) - T(T(two*x)*x) },
		func(a, b T) T { return 1 - abs(a-b) })
	return (t1 - T((two/n)*s1)) + T((c2/(n*n))*s2), nil
}

// UnanchoredDiscrepancySquared returns the square of the unanchored L2
// discrepancy of row-major points in [0, 1] (a dimensionless value).
//
// With f(x) = x*(1-x)/2 and g(a,b) = min(a,b)-a*b it computes
// ((1/12)^dim - (2/n)*s1) + s2/(n*n); sums and order follow
// SymmetricDiscrepancySquared. Work is n*n*dim.
//
// Errors: the same as SymmetricDiscrepancySquared.
func UnanchoredDiscrepancySquared[T Float](points []T, dim int) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := T(count)
	two := fromF64[T](2)
	t1 := productFromOne(fromF64[T](1.0/12.0), dim)
	s1, s2 := termSums(points, dim,
		func(x T) T { return T(x*(1-x)) / two },
		func(a, b T) T { return minOf(a, b) - T(a*b) })
	value := (t1 - T((two/n)*s1)) + s2/(n*n)
	if !isFinite(value) {
		return 0, &InvalidInputError{Name: "weights", Reason: "the result overflows"}
	}
	return value, nil
}

// L2StarDiscrepancySquared returns the square of the L2-star discrepancy
// (Warnock's formula) of row-major points in [0, 1] (a dimensionless value).
//
// With f(x) = 1-x*x and g(a,b) = 1-max(a,b) it computes
// (t1 - c1*s1/n) + s2/(n*n), t1 = (1/3)^dim, c1 = (1/2)^(dim-1), s1 the sum over
// points of the coordinate products of f, s2 the sum over ordered pairs (i outer,
// j inner) of the products of g. Work is n*n*dim; the result is the square, not
// the root.
//
// Errors: *InvalidInputError "dim" (dim < 1), then "points" (length not a
// positive multiple of dim, NaN or a coordinate outside [0, 1]).
func L2StarDiscrepancySquared[T Float](points []T, dim int) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := T(count)
	t1 := productFromOne(fromF64[T](1.0/3.0), dim)
	c1 := productFromOne(fromF64[T](0.5), dim-1)
	s1, s2 := termSums(points, dim,
		func(x T) T { return 1 - T(x*x) },
		func(a, b T) T { return 1 - maxOf(a, b) })
	return (t1 - T(c1*s1)/n) + s2/(n*n), nil
}

// CenteredDiscrepancySquared returns the square of the centered L2
// discrepancy of row-major points in [0, 1] (a dimensionless value).
//
// With u = |x-1/2|, f(x) = 1+u/2-u*u/2 and, from the left,
// g(a,b) = 1+|a-1/2|/2+|b-1/2|/2-|a-b|/2 it computes (t1 - c1*s1/n) + s2/(n*n),
// t1 = (13/12)^dim, c1 = 2, s1 and s2 as in L2StarDiscrepancySquared.
// Work is n*n*dim.
//
// Errors: the same as L2StarDiscrepancySquared.
func CenteredDiscrepancySquared[T Float](points []T, dim int) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := T(count)
	half := fromF64[T](0.5)
	t1 := productFromOne(fromF64[T](13.0/12.0), dim)
	c1 := fromF64[T](2)
	s1, s2 := termSums(points, dim,
		func(x T) T {
			u := abs(x - half)
			return 1 + T(u*half) - T(T(u*u)*half)
		},
		func(a, b T) T {
			d := abs(a - b)
			return 1 + T(abs(a-half)*half) + T(abs(b-half)*half) - T(d*half)
		})
	return (t1 - T(c1*s1)/n) + s2/(n*n), nil
}

// pointCount checks dim, then the length of points, then each coordinate, and returns n.
func pointCount[T Float](points []T, dim int) (int, error) {
	if dim < 1 {
		return 0, &InvalidInputError{Name: "dim", Reason: "must be at least 1"}
	}
	if len(points) < dim || len(points)%dim != 0 {
		return 0, &InvalidInputError{Name: "points", Reason: "the length must be a non-zero multiple of dim"}
	}
	for _, x := range points {
		if isNaN(x) || x < 0 || x > 1 {
			return 0, &InvalidInputError{Name: "points", Reason: "a coordinate must lie in [0, 1] and not be NaN"}
		}
	}
	return len(points) / dim, nil
}

// productFromOne returns factor multiplied times times, starting from 1.
func productFromOne[T Float](factor T, times int) T {
	value := T(1)
	for range times {
		value *= factor
	}
	return value
}

// termSums returns s1 over the points in order and s2 over the ordered pairs
// (i outer, j inner); each product runs over the coordinates in order from 1.
func termSums[T Float](points []T, dim int, f func(T) T, g func(a, b T) T) (s1, s2 T) {
	for i := 0; i+dim <= len(points); i += dim {
		prod := T(1)
		for _, x := range points[i : i+dim] {
			prod *= f(x)
		}
		s1 += prod
	}
	for i := 0; i+dim <= len(points); i += dim {
		for j := 0; j+dim <= len(points); j += dim {
			prod := T(1)
			for k := range dim {
				prod *= g(points[i+k], points[j+k])
			}
			s2 += prod
		}
	}
	return s1, s2
}

// StarDiscrepancy1d returns the star discrepancy of a nonempty
// one-dimensional point set in [0, 1] (a dimensionless value).
//
// It sorts a copy of the points in the first n slots of work and computes
// 1/(2n) + max_i |x_i - (2i-1)/(2n)| for the sorted x_i, i from 1. Sorting
// costs O(n log n).
//
// Errors: *InvalidInputError "points" (empty, NaN or a coordinate outside
// [0, 1]), then *LengthMismatchError "work" (fewer than n slots). An error
// leaves work unchanged.
func StarDiscrepancy1d[T Float](points, work []T) (T, error) {
	count, err := pointCount(points, 1)
	if err != nil {
		return 0, err
	}
	sorted, err := starWork(work, len(points))
	if err != nil {
		return 0, err
	}
	copy(sorted, points)
	slices.Sort(sorted)
	n := T(count)
	twice := n + n
	largest := T(0)
	for i, x := range sorted {
		rank := fromU64[T](uint64(i)) + 1
		gap := x - (rank+rank-1)/twice
		if gap < 0 {
			gap = 0 - gap
		}
		if gap > largest {
			largest = gap
		}
	}
	return 1/twice + largest, nil
}

// StarDiscrepancy2d returns the star discrepancy of interleaved
// two-dimensional points (x, y) in [0, 1] (a dimensionless value).
//
// Over every a in the x grid plus {1} and every b in the y grid plus {1} it
// returns the maximum of closed(a,b)/n - a*b and a*b - open(a,b)/n; closed
// counts both coordinates with <=, open with <. The first 2n slots of work hold
// the sorted x and y coordinates. Work is O(n^3).
//
// Errors: *InvalidInputError "points" (empty, odd length, NaN or a coordinate
// outside [0, 1]), then *LengthMismatchError "work" (fewer than 2n slots). An
// error leaves work unchanged.
func StarDiscrepancy2d[T Float](points, work []T) (T, error) {
	count, err := pointCount(points, 2)
	if err != nil {
		return 0, err
	}
	sorted, err := starWork(work, len(points))
	if err != nil {
		return 0, err
	}
	xs, ys := sorted[:count], sorted[count:]
	for i := range count {
		xs[i], ys[i] = points[2*i], points[2*i+1]
	}
	slices.Sort(xs)
	slices.Sort(ys)
	n := T(count)
	largest := T(0)
	for _, a := range append(slices.Clone(xs), 1) {
		for _, b := range append(slices.Clone(ys), 1) {
			open, closed := countBelow(points, a, b)
			volume := T(a * b)
			largest = maxOf(largest, fromU64[T](closed)/n-volume)
			largest = maxOf(largest, volume-fromU64[T](open)/n)
		}
	}
	return largest, nil
}

// countBelow counts the points below (open) and not above (closed) (a, b).
func countBelow[T Float](points []T, a, b T) (open, closed uint64) {
	for i := 0; i+1 < len(points); i += 2 {
		x, y := points[i], points[i+1]
		if x < a && y < b {
			open++
		}
		if x <= a && y <= b {
			closed++
		}
	}
	return open, closed
}

func starWork[T Float](work []T, expected int) ([]T, error) {
	if len(work) < expected {
		return nil, &LengthMismatchError{Name: "work", Expected: expected, Got: len(work)}
	}
	return work[:expected], nil
}
