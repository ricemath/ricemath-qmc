function [result, err] = dimension_seed(seed, j)
% DIMENSION_SEED Evaluate the C library dimension_seed function.
% Usage: result = ricemath.qmc.dimension_seed(seed, j)
% Inputs: seed, j; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('dimension_seed', seed, j);
    else
        result = ricemath_qmc_call('dimension_seed', seed, j);
    end
end
