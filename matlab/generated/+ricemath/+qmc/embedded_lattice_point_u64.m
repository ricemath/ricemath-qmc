function [result, err] = embedded_lattice_point_u64(i, m_max, generator, varargin)
% EMBEDDED_LATTICE_POINT_U64 Call the C library; single inputs select single precision.
% Usage: [result, err] = ricemath.qmc.embedded_lattice_point_u64(i, m_max, generator, varargin)
% Inputs: real vectors, scalar counts, or an unchanged sobol_table_init table.
% out_len counts elements; CBC returns generator and criterion fields.
% Buffers return columns; slice lengths and scratch are automatic.
% Errors: ricemath:qmc:<kind>, or full C detail in err.
% Copyright (c) 2026 Kevin J. Rice

    if nargout > 1
        [result, err] = ricemath_qmc_call('embedded_lattice_point_u64', i, m_max, generator, varargin{:});
    else
        result = ricemath_qmc_call('embedded_lattice_point_u64', i, m_max, generator, varargin{:});
    end
end
