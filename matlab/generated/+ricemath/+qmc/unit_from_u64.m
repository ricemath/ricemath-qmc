function [result, err] = unit_from_u64(x)
% UNIT_FROM_U64 Evaluate the C library unit_from_u64 function.
% Usage: result = ricemath.qmc.unit_from_u64(x)
% Inputs: x; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('unit_from_u64', x);
    else
        result = ricemath_qmc_call('unit_from_u64', x);
    end
end
