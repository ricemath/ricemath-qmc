function [result, err] = nth_prime(j, varargin)
% NTH_PRIME Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.nth_prime(j, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Inputs broadcast; output has the broadcast shape.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('nth_prime', j, varargin{:});
    else
        result = ricemath_qmc_call('nth_prime', j, varargin{:});
    end
end
