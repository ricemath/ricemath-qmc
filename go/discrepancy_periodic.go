package qmc

// Every product that feeds a sum is written T(x*y) + z, so no platform fuses it.

// WrapAroundDiscrepancySquared returns the square of the wrap-around L2
// discrepancy of row-major points (a dimensionless value, not the root).
//
// With d = |x_ik - x_jk|: t1 = -(4/3)^dim (repeated multiplication from 1, then
// the sign), s2 = sum_i sum_j prod_k (3/2 - d*(1-d)) over every ordered pair
// (i outer, j inner, coordinates in order), result = (t1 - 0) + s2/(n*n).
// Point i is points[i*dim:(i+1)*dim]; coordinates lie in [0, 1]. Work is
// n*n*dim products.
//
// Errors: *InvalidInputError "dim" (dim < 1), then "points" (length not a
// positive multiple of dim, NaN or a coordinate outside [0, 1]).
func WrapAroundDiscrepancySquared[T Float](points []T, dim int) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := fromU64[T](nonNegU64(count))
	t1 := -productFromOne(fromF64[T](4.0/3.0), dim)
	threeHalves := fromF64[T](1.5)
	s2 := T(0)
	for i := 0; i+dim <= len(points); i += dim {
		for j := 0; j+dim <= len(points); j += dim {
			prod := T(1)
			for k := range dim {
				d := abs(points[i+k] - points[j+k])
				prod *= threeHalves - T(d*(1-d))
			}
			s2 += prod
		}
	}
	return (t1 - 0) + s2/(n*n), nil
}

// MixtureDiscrepancySquared returns the square of the mixture discrepancy of
// row-major points (a dimensionless value, not the root).
//
// With u = |x_ik - 1/2|, a = x_ik, b = x_jk, d = |a-b|: t1 = (19/12)^dim
// (repeated multiplication from 1), s1 = sum_i prod_k (5/3 - u/4 - u*u/4),
// s2 = sum_i sum_j prod_k (15/8 - |a-1/2|/4 - |b-1/2|/4 - 3d/4 + d*d/2) over
// every ordered pair (i outer, j inner, coordinates in order, each kernel
// evaluated from the left), result = (t1 - 2*s1/n) + s2/(n*n). Work is
// n*n*dim products.
//
// Errors: the same as WrapAroundDiscrepancySquared.
func MixtureDiscrepancySquared[T Float](points []T, dim int) (T, error) {
	count, err := pointCount(points, dim)
	if err != nil {
		return 0, err
	}
	n := fromU64[T](nonNegU64(count))
	t1 := productFromOne(fromF64[T](19.0/12.0), dim)
	s1 := mixtureS1(points, dim)
	s2 := mixtureS2(points, dim)
	two := fromF64[T](2)
	return (t1 - (two*s1)/n) + s2/(n*n), nil
}

func mixtureS1[T Float](points []T, dim int) T {
	fiveThirds, quarter := fromF64[T](5.0/3.0), fromF64[T](0.25)
	s1 := T(0)
	for i := 0; i+dim <= len(points); i += dim {
		prod := T(1)
		for _, x := range points[i : i+dim] {
			u := abs(x - 0.5)
			prod *= (fiveThirds - T(u*quarter)) - T(T(u*u)*quarter)
		}
		s1 += prod
	}
	return s1
}

func mixtureS2[T Float](points []T, dim int) T {
	fifteenEighths, quarter := fromF64[T](15.0/8.0), fromF64[T](0.25)
	threeQuarters, half := fromF64[T](0.75), fromF64[T](0.5)
	s2 := T(0)
	for i := 0; i+dim <= len(points); i += dim {
		for j := 0; j+dim <= len(points); j += dim {
			prod := T(1)
			for k := range dim {
				ak, bk := points[i+k], points[j+k]
				d := abs(ak - bk)
				ua, ub := abs(ak-0.5), abs(bk-0.5)
				term := (((fifteenEighths - T(ua*quarter)) - T(ub*quarter)) - T(d*threeQuarters)) + T(T(d*d)*half)
				prod *= term
			}
			s2 += prod
		}
	}
	return s2
}
