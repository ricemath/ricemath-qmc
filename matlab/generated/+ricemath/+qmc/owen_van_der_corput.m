function [result, err] = owen_van_der_corput(n, seed)
% OWEN_VAN_DER_CORPUT Evaluate the C library owen_van_der_corput function.
% Usage: result = ricemath.qmc.owen_van_der_corput(n, seed)
% Inputs: n, seed; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('owen_van_der_corput', n, seed);
    else
        result = ricemath_qmc_call('owen_van_der_corput', n, seed);
    end
end
