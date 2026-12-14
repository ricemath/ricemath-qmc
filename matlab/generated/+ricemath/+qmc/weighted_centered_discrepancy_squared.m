function [result, err] = weighted_centered_discrepancy_squared(points, dim, weights)
% WEIGHTED_CENTERED_DISCREPANCY_SQUARED Call the C ABI with real vectors and scalar counts.
% Usage: [result, err] = ricemath.qmc.weighted_centered_discrepancy_squared(points, dim, weights)
% Slice lengths and scratch buffers are automatic; out_len counts elements.
% Output buffers are columns; single inputs select single precision.
% CBC returns generator and criterion fields. Tables have dim and storage fields.
% Table inputs must be unchanged results of sobol_table_init.
% Errors throw ricemath:qmc:<kind>, or return full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('weighted_centered_discrepancy_squared', points, dim, weights);
    else
        result = ricemath_qmc_call('weighted_centered_discrepancy_squared', points, dim, weights);
    end
end
