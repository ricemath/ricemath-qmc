function [result, err] = owen_van_der_corput(n, seed, varargin)
% OWEN_VAN_DER_CORPUT Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.owen_van_der_corput(n, seed, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Inputs broadcast; output has the broadcast shape.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('owen_van_der_corput', n, seed, varargin{:});
    else
        result = ricemath_qmc_call('owen_van_der_corput', n, seed, varargin{:});
    end
end
