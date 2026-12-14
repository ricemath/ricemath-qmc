function result = ricemath_qmc_call(name, varargin)
    % RICEMATH_QMC_CALL Dispatch a namespace wrapper to the C MEX gateway.
    % Inputs: export name and real numeric arrays. Output: C result with input shape.
    % Errors: ricemath:qmc:<kind> with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_qmc_mex(name, varargin{:});
end
