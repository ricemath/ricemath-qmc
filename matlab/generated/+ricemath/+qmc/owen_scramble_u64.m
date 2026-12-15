function [result, err] = owen_scramble_u64(x, seed, varargin)
% OWEN_SCRAMBLE_U64 Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.owen_scramble_u64(x, seed, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Inputs broadcast; output has the broadcast shape.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('owen_scramble_u64', x, seed, varargin{:});
    else
        result = ricemath_qmc_call('owen_scramble_u64', x, seed, varargin{:});
    end
end
