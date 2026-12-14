function result = version()
% VERSION Return the C library version string.
% Usage: result = ricemath.qmc.version(); no inputs; output is text.
% Errors: none.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_qmc_call('version');
end
% Hand edit
