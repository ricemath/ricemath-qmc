% EXAMPLE Generate points and calculate a discrepancy through the C library.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.qmc.radical_inverse(uint64(5), 3);
fprintf('radical inverse: %.12g\n', x);
p = ricemath.qmc.halton_point(uint64(5), 2);
fprintf('Halton point: %.12g %.12g\n', p);
s = ricemath.qmc.sobol_point(uint64(5), 2, 'single');
fprintf('Sobol point (single): %.12g %.12g\n', s);
l = ricemath.qmc.lattice_point(uint64(5), uint64(8), uint64([1, 3]));
fprintf('lattice point: %.12g %.12g\n', l);
d = ricemath.qmc.centered_discrepancy_squared(p, 2);
fprintf('centered discrepancy squared: %.12g\n', d);
[result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
assert(isempty(result));
fprintf('error (%s, %.12g): %s\n', err.kind_name, err.status, err.message);
