function [result, err] = ricemath_qmc_call(name, varargin)
    % RICEMATH_QMC_CALL Dispatch a namespace wrapper to the C MEX gateway.
    % Inputs: export name, real vectors, scalar counts, or an initialized table.
    % Outputs: C result and optional full C status/detail; errors throw if omitted.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isempty(varargin) && isequal(varargin{end}, 'single')
        name = [name '_f32'];
        varargin(end) = [];
    end
    [result, detail] = ricemath_qmc_mex(name, varargin{:});
    err = [];
    if detail.code == 0
        return
    end
    result = [];
    kinds = {'invalid_input', 'length_mismatch', 'null_pointer', 'panic', 'unknown_error'};
    kind = double(bitand(detail.code, int32(255)));
    kind_name = 'unknown';
    if kind >= 1 && kind <= numel(kinds)
        kind_name = kinds{kind};
    end
    err = struct('status', detail.code, 'kind_name', kind_name, ...
                 'field', detail.field, 'reason', detail.reason);
    fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for k = 1:numel(fields)
        if bitget(detail.set, k)
            err.(fields{k}) = detail.(fields{k});
        end
    end
    if kind == 2
        err.message = sprintf('length of %s is %u, it must be %u', ...
                              err.field, err.found, err.expected);
    else
        err.message = sprintf('invalid input %s: %s', err.field, err.reason);
    end
    if nargout < 2
        error(['ricemath:qmc:' kind_name], '%s', err.message);
    end
end
