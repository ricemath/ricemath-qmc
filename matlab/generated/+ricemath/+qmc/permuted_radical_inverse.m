function [result, err] = permuted_radical_inverse(n, base, seed)
% PERMUTED_RADICAL_INVERSE Evaluate the C library permuted_radical_inverse function.
% Usage: result = ricemath.qmc.permuted_radical_inverse(n, base, seed)
% Inputs: n, base, seed; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('permuted_radical_inverse', n, base, seed);
    else
        result = ricemath_qmc_call('permuted_radical_inverse', n, base, seed);
    end
end
