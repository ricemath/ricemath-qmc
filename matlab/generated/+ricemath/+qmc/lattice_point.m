function [result, err] = lattice_point(n, n_points, generator)
% LATTICE_POINT Call the C ABI with real vectors and scalar counts.
% Usage: [result, err] = ricemath.qmc.lattice_point(n, n_points, generator)
% Slice lengths and scratch buffers are automatic; out_len counts elements.
% Output buffers are columns; single inputs select single precision.
% CBC returns generator and criterion fields. Tables have dim and storage fields.
% Table inputs must be unchanged results of sobol_table_init.
% Errors throw ricemath:qmc:<kind>, or return full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('lattice_point', n, n_points, generator);
    else
        result = ricemath_qmc_call('lattice_point', n, n_points, generator);
    end
end
