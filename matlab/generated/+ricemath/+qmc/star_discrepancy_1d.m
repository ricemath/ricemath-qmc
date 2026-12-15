function [result, err] = star_discrepancy_1d(points, varargin)
% STAR_DISCREPANCY_1D Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.star_discrepancy_1d(points, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Buffers return columns; slice lengths and scratch are automatic.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('star_discrepancy_1d', points, varargin{:});
    else
        result = ricemath_qmc_call('star_discrepancy_1d', points, varargin{:});
    end
end
