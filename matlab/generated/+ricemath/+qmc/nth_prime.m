function [result, err] = nth_prime(j)
% NTH_PRIME Evaluate the C library nth_prime function.
% Usage: result = ricemath.qmc.nth_prime(j)
% Inputs: j; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('nth_prime', j);
    else
        result = ricemath_qmc_call('nth_prime', j);
    end
end
