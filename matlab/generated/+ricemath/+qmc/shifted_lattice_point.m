function [result, err] = shifted_lattice_point(n, n_points, generator, shift, varargin)
% SHIFTED_LATTICE_POINT Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.shifted_lattice_point(n, n_points, generator, shift, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Buffers return columns; slice lengths and scratch are automatic.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('shifted_lattice_point', n, n_points, generator, shift, varargin{:});
    else
        result = ricemath_qmc_call('shifted_lattice_point', n, n_points, generator, shift, varargin{:});
    end
end
