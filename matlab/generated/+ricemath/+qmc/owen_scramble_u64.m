function [result, err] = owen_scramble_u64(x, seed)
% OWEN_SCRAMBLE_U64 Evaluate the C library owen_scramble_u64 function.
% Usage: result = ricemath.qmc.owen_scramble_u64(x, seed)
% Inputs: x, seed; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('owen_scramble_u64', x, seed);
    else
        result = ricemath_qmc_call('owen_scramble_u64', x, seed);
    end
end
