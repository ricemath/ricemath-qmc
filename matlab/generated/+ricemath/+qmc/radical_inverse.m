function [result, err] = radical_inverse(n, base)
% RADICAL_INVERSE Evaluate the C library radical_inverse function.
% Usage: result = ricemath.qmc.radical_inverse(n, base)
% Inputs: n, base; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('radical_inverse', n, base);
    else
        result = ricemath_qmc_call('radical_inverse', n, base);
    end
end
