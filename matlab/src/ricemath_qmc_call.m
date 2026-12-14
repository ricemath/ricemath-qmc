function [result, err] = ricemath_qmc_call(name, varargin)
    % RICEMATH_QMC_CALL Dispatch a namespace wrapper to the C MEX gateway.
    % Inputs: export name, real vectors, scalar counts, or an initialized table.
    % Outputs: C result and optional err (status, kind_name, message, detail);
    % without err a C status throws ricemath:qmc:<kind name>.
    % Copyright (c) 2026 Kevin J. Rice
    [result, raw] = ricemath_qmc_mex(name, varargin{:});
    if raw.code == 0
        err = [];
        return;
    end
    err = struct('status', double(raw.code), ...
                 'kind_name', kind_name(raw.code), ...
                 'message', describe(raw));
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for k = 1:numel(names)
        if bitand(raw.set, 2 ^ (k - 1)) ~= 0
            err.(names{k}) = raw.(names{k});
        end
    end
    err.field = raw.field;
    err.reason = raw.reason;
    if nargout < 2
        error(['ricemath:qmc:' err.kind_name], '%s', err.message);
    end
end

function text = kind_name(code)
    % KIND_NAME Name the C error kind from the status code.
    kinds = {'invalid_input', 'length_mismatch'};
    index = mod(double(code), 256);
    if index >= 1 && index <= numel(kinds)
        text = kinds{index};
    else
        text = 'unknown_error';
    end
end

function text = number(value)
    % NUMBER Shortest %.17g text that reads back the same value.
    text = sprintf('%.15g', value);
    for digits = 16:17
        if str2double(text) == value
            return;
        end
        text = sprintf(['%.' num2str(digits) 'g'], value);
    end
end

function text = describe(raw)
    % DESCRIBE Message in the words of the Rust Display text.
    if mod(double(raw.code), 256) == 2 && bitand(raw.set, 3) == 3
        text = sprintf('length of %s is %s, it must be %s', raw.field, ...
                       number(double(raw.found)), number(double(raw.expected)));
    else
        text = sprintf('invalid input %s: %s', raw.field, raw.reason);
    end
end
