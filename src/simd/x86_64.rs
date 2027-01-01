//! Packed independent discrepancy lanes, in scalar operation order.
use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_andnot_pd, _mm256_andnot_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_max_pd, _mm256_max_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd,
    _mm256_sub_ps,
};

fn coefficients<T: Float>(dim: usize, n: usize, method: u8) -> [T; 3] {
    let base = T::from_f64(match method {
        0 => 1.0 / 3.0,
        1 => 13.0 / 12.0,
        2 => 4.0 / 3.0,
        _ => 19.0 / 12.0,
    });
    let mut t1 = T::ONE;
    let mut c1 = if method == 0 {
        T::ONE
    } else {
        T::from_f64(2.0)
    };
    for k in 0..dim {
        t1 = t1 * base;
        if method == 0 && k > 0 {
            c1 = c1 * T::HALF;
        }
    }
    if method == 2 {
        t1 = -t1;
    }
    [t1, c1, T::from_u64(n as u64)]
}

macro_rules! packed {
    ($name:ident, $t:ty, $lanes:literal, $set:ident, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $max:ident, $andnot:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(points: &[&[T]], dim: usize, method: u8) -> [T; $lanes] {
            let c = |x| $set(<$t as Float>::from_f64(x));
            let one = c(1.0);
            let half = c(0.5);
            let quarter = c(0.25);
            let abs = |x| $andnot(c(-0.0), x);
            let at = |index: usize| {
                let values: [$t; $lanes] = core::array::from_fn(|lane| {
                    points.get(lane).and_then(|p| p.get(index)).map_or(
                        <$t as Float>::ZERO,
                        |value| {
                            // SAFETY: run selects this kernel only when sealed T is $t.
                            unsafe { *core::ptr::from_ref::<T>(value).cast::<$t>() }
                        },
                    )
                });
                // SAFETY: values contains exactly the number of lanes read, unaligned is allowed.
                unsafe { $load(values.as_ptr()) }
            };
            let n = points.first().map_or(0, |p| p.len() / dim);
            let [t1, c1, count] = coefficients::<$t>(dim, n, method).map(|x| $set(x));
            let mut s1 = c(0.0);
            let mut s2 = c(0.0);
            for i in 0..n {
                let mut prod = one;
                if method != 2 {
                    for k in 0..dim {
                        let x = at(i * dim + k);
                        let u = abs($sub(x, half));
                        let f = match method {
                            0 => $sub(one, $mul(x, x)),
                            1 => $sub($add(one, $mul(u, half)), $mul($mul(u, u), half)),
                            _ => $sub(
                                $sub(c(5.0 / 3.0), $mul(u, quarter)),
                                $mul($mul(u, u), quarter),
                            ),
                        };
                        prod = $mul(prod, f);
                    }
                    s1 = $add(s1, prod);
                }
                for j in 0..n {
                    prod = one;
                    for k in 0..dim {
                        let a = at(i * dim + k);
                        let b = at(j * dim + k);
                        let d = abs($sub(a, b));
                        let ua = abs($sub(a, half));
                        let ub = abs($sub(b, half));
                        let g = match method {
                            0 => $sub(one, $max(a, b)),
                            1 => $sub(
                                $add($add(one, $mul(ua, half)), $mul(ub, half)),
                                $mul(d, half),
                            ),
                            2 => $sub(c(1.5), $mul(d, $sub(one, d))),
                            _ => $add(
                                $sub(
                                    $sub($sub(c(15.0 / 8.0), $mul(ua, quarter)), $mul(ub, quarter)),
                                    $mul(d, c(0.75)),
                                ),
                                $mul($mul(d, d), half),
                            ),
                        };
                        prod = $mul(prod, g);
                    }
                    s2 = $add(s2, prod);
                }
            }
            let first = if method == 2 {
                $sub(t1, c(0.0))
            } else {
                $sub(t1, $div($mul(c1, s1), count))
            };
            let result = $add(first, $div(s2, $mul(count, count)));
            let mut values = [<$t as Float>::ZERO; $lanes];
            // SAFETY: values has space for every lane; the store permits unaligned memory.
            unsafe { $store(values.as_mut_ptr(), result) };
            values.map(|x| T::from_f64(x.to_f64()))
        }
    };
}
packed!(
    f64_lanes,
    f64,
    4,
    _mm256_set1_pd,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_max_pd,
    _mm256_andnot_pd
);
packed!(
    f32_lanes,
    f32,
    8,
    _mm256_set1_ps,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_max_ps,
    _mm256_andnot_ps
);

#[target_feature(enable = "avx2")]
pub(super) unsafe fn run<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
    method: u8,
) {
    let lanes = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    let scalar = match method {
        0 => crate::l2_star_discrepancy_squared,
        1 => crate::centered_discrepancy_squared,
        2 => crate::wrap_around_discrepancy_squared,
        _ => crate::mixture_discrepancy_squared,
    };
    for ((p, d), o) in points
        .chunks(lanes)
        .zip(dims.chunks(lanes))
        .zip(out.chunks_mut(lanes))
    {
        let dim = d.first().copied().unwrap_or(0);
        let len = p.first().map_or(0, |p| p.len());
        let valid = p.len() == lanes
            && dim > 0
            && len >= dim
            && len % dim == 0
            && d.iter().all(|&d| d == dim)
            && p.iter().all(|p| {
                p.len() == len
                    && p.iter()
                        .all(|&x| !x.is_nan() && x >= T::ZERO && x <= T::ONE)
            });
        if valid {
            if lanes == 4 {
                // SAFETY: this function requires AVX2, and all lanes have validated equal shapes.
                let result = unsafe { f64_lanes(p, dim, method) };
                for (o, value) in o.iter_mut().zip(result) {
                    *o = crate::discrepancy::finite_discrepancy(value);
                }
            } else {
                // SAFETY: this function requires AVX2, and all lanes have validated equal shapes.
                let result = unsafe { f32_lanes(p, dim, method) };
                for (o, value) in o.iter_mut().zip(result) {
                    *o = crate::discrepancy::finite_discrepancy(value);
                }
            }
        } else {
            for ((p, &d), o) in p.iter().zip(d).zip(o) {
                *o = scalar(p, d);
            }
        }
    }
}
