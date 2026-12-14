function [result, err] = sobol_point_u64_with(table, n, out_len)
% SOBOL_POINT_U64_WITH Call the C ABI with real vectors and scalar counts.
% Usage: [result, err] = ricemath.qmc.sobol_point_u64_with(table, n, out_len)
% Slice lengths and scratch buffers are automatic; out_len counts elements.
% Output buffers are columns; single inputs select single precision.
% CBC returns generator and criterion fields. Tables have dim and storage fields.
% Table inputs must be unchanged results of sobol_table_init.
% Errors throw ricemath:qmc:<kind>, or return full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('sobol_point_u64_with', table, n, out_len);
    else
        result = ricemath_qmc_call('sobol_point_u64_with', table, n, out_len);
    end
end
