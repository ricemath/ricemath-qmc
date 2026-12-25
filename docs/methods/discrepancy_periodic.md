# Methods of src/discrepancy_periodic.rs

Checks as in `docs/methods/discrepancy.md`: `dim >= 1`, `points.len()` a non-zero multiple of `dim`, each coordinate in `[0, 1]` and not NaN (`InvalidInput` named `dim` or `points`). Both functions return the squared value. The sums run over all ordered pairs of points, so the time is `N^2 d`.

## wrap_around_discrepancy_squared

**Equation:** `-(4/3)^d + (1/N^2) sum over i, l of prod over k of (3/2 - |a - b| (1 - |a - b|))`, with `a = x_ik` and `b = x_lk`.

**Steps in the code:** validate; `t1 = -(4/3)^d` by `d` multiplications; the double sum; the result is `t1 + S2 / N^2`.

**Source:** the wrap-around L2 discrepancy is published by Hickernell (1998); the work was not read. The function stays in the gap list.

## mixture_discrepancy_squared

**Equation:** `(19/12)^d - (2/N) S1 + S2 / N^2`, with `u = |x - 1/2|`, `f(x) = 5/3 - u/4 - u^2/4`, and, for `ua = |a - 1/2|`, `ub = |b - 1/2|`, `d = |a - b|`: `g(a, b) = 15/8 - ua/4 - ub/4 - 3d/4 + d^2/2`.

**Steps in the code:** validate; `t1 = (19/12)^d`; the sum over points and the double sum, with the subtractions and the final addition made from the left; combine as `(t1 - 2 S1 / N) + S2 / N^2`.

**Source:** the mixture discrepancy is published by Zhou, Fang and Ning (2013); the work was not read. The function stays in the gap list.
