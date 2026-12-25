# Methods of src/discrepancy.rs

Common rules. `points` holds `N` points of dimension `d`, one point after the other. Checks (`InvalidInput` unless stated): `dim >= 1` (named `dim`); `points.len()` is a non-zero multiple of `dim` (named `points`); each coordinate is in `[0, 1]` and not NaN (named `points`). The functions return the squared discrepancy. They add plain sums in the order of the loops, and they use no allocation. The double sum is over all ordered pairs `(i, l)`, so it takes `N^2 d` steps.

Notation: `S1 = sum over i of prod over k of f(x_ik)` and `S2 = sum over i, l of prod over k of g(x_ik, x_lk)`.

All the formulas below are written from what the code does. The named works were not read.

## l2_star_discrepancy_squared

**Equation:** `3^(-d) - 2^(1-d) S1 / N + S2 / N^2`, with `f(x) = 1 - x^2` and `g(a, b) = 1 - max(a, b)`.

**Steps:** validate; `t1 = (1/3)^d` by `d` multiplications; `c1 = (1/2)^(d-1)`; both sums in one pass each; combine as `(t1 - c1 * S1 / N) + S2 / N^2`.

**Source:** the definition of this crate (design point Q9). The spec names Warnock (1972) for the closed form; it was not read and has no work entry. The function stays in the gap list.

## centered_discrepancy_squared

**Equation:** `(13/12)^d - (2/N) S1 + S2 / N^2`, with `u = |x - 1/2|`, `f(x) = 1 + u/2 - u^2/2` and `g(a, b) = 1 + |a - 1/2|/2 + |b - 1/2|/2 - |a - b|/2`.

**Steps:** validate; `t1 = (13/12)^d`; the sums as above; combine as `(t1 - 2 S1 / N) + S2 / N^2`.

**Source:** the centered L2 discrepancy is published by Hickernell (1998); the work was not read, so the function stays in the gap list.

## weighted_l2_star_discrepancy_squared

**Equation:** `prod over k of (1 + w_k/3) - (2/N) S1 + S2 / N^2`, with `f(x) = 1 + w_k (1 - x^2) / 2` and `g(a, b) = 1 + w_k (1 - max(a, b))`, where the factor of coordinate `k` uses the weight `w_k`.

**Steps:** validate the points, then `weights.len() == dim` (`LengthMismatch` named `weights`) and weights finite and not negative (`InvalidInput` named `weights`). One shared routine does the weighted sums for both weighted functions.

**Source:** the product-weighted form follows the spec (Warnock; Hickernell 1998). Neither was read; the function stays in the gap list.

## weighted_centered_discrepancy_squared

**Equation:** `prod over k of (1 + w_k/12) - (2/N) S1 + S2 / N^2`, with `u = |x - 1/2|`, `f_k(x) = 1 + w_k (u/2 - u^2/2)` and `g_k(a, b) = 1 + w_k (|a - 1/2|/2 + |b - 1/2|/2 - |a - b|/2)`.

**Steps and errors:** as for `weighted_l2_star_discrepancy_squared`.

**Source:** Hickernell (1998), not read; the function stays in the gap list.

## symmetric_discrepancy_squared

**Equation:** `(4/3)^d - (2/N) S1 + (2^d / N^2) S2`, with `f(x) = 1 + 2x - 2x^2` and `g(a, b) = 1 - |a - b|`.

**Steps:** validate; the two sums by the shared routine; combine as `(t1 - (2/N) S1) + (2^d / N^2) S2`.

**Source:** Hickernell (1998), not read; the function stays in the gap list.

## unanchored_discrepancy_squared

**Equation:** `(1/12)^d - (2/N) S1 + S2 / N^2`, with `f(x) = x (1 - x) / 2` and `g(a, b) = min(a, b) - a b`.

**Steps:** as for `symmetric_discrepancy_squared`.

**Source:** Hickernell (1998), not read; the function stays in the gap list.

## star_discrepancy_1d

**Calculates:** the star discrepancy `D*` of `N` points in one dimension (not squared).

**Equation:** with the points sorted, `x_(1) <= ... <= x_(N)`: `D* = 1/(2N) + max over i of |x_(i) - (2i - 1)/(2N)|`.

**Steps in the code:** validate with `dim = 1`; `work.len() >= N` (`LengthMismatch` named `work`); copy the points into `work`, sort them, take the largest gap, add `1/(2N)`.

**Source:** no source was read and no derivation is written. The function stays in the gap list.

## star_discrepancy_2d

**Calculates:** the star discrepancy `D*` of `N` points in two dimensions (not squared).

**Equation:** the largest of `|A(B)/N - vol(B)|` over the boxes `B = [0, a) x [0, b)` of the grid of point coordinates and 1, where `A(B)` counts the points in `B`.

**Steps in the code:** validate with `dim = 2`; `work.len() >= 2N`. Sweep the distinct `x` values `a` in increasing order. Keep the `y` values of the points with `x < a` (open strip) and `x <= a` (closed strip) in two sorted slices of `work`. For each distinct `y` value `b` of a strip, compare the count in the closed strip with `a b` from above and the count in the open strip with `a b` from below; also test `b = 1`. The sweep ends at `a = 1`. Each insertion shifts a sorted slice, so the time is at most about `N^2`.

**Source:** no source was read and no derivation is written. The function stays in the gap list.
