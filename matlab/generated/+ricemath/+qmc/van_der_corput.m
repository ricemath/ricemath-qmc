function [result, err] = van_der_corput(n)
% VAN_DER_CORPUT Evaluate the C library van_der_corput function.
% Usage: result = ricemath.qmc.van_der_corput(n)
% Inputs: n; real integer counts, indices or seeds (dimensionless).
% Inputs broadcast; a single input selects single precision.
% Output: C scalar or fraction fields, with the broadcast input shape.
% Errors: ricemath:qmc:<C kind>, with C field and reason text.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('van_der_corput', n);
    else
        result = ricemath_qmc_call('van_der_corput', n);
    end
end
