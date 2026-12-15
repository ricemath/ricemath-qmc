function [result, err] = scrambled_radical_inverse(n, base, seed, varargin)
% SCRAMBLED_RADICAL_INVERSE Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.scrambled_radical_inverse(n, base, seed, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Inputs broadcast; output has the broadcast shape.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('scrambled_radical_inverse', n, base, seed, varargin{:});
    else
        result = ricemath_qmc_call('scrambled_radical_inverse', n, base, seed, varargin{:});
    end
end
