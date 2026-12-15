function [result, err] = ricemath_qmc_call(name, varargin)
    % RICEMATH_QMC_CALL Dispatch a namespace wrapper to the C MEX gateway.
    % Inputs: export name, real vectors, scalar counts, or an initialized table.
    % Outputs: C result and optional full C status/detail; errors throw if omitted.
    % Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_qmc_mex(name, varargin{:});
    else
        result = ricemath_qmc_mex(name, varargin{:});
    end
end
