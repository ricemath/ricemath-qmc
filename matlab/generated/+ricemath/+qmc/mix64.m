function [result, err] = mix64(x)
% MIX64 Evaluate the C library mix64 function.
% Usage: result = ricemath.qmc.mix64(x)
% Inputs: x; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('mix64', x);
    else
        result = ricemath_qmc_call('mix64', x);
    end
end
