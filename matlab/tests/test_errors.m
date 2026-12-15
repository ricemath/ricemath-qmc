function test_errors()
    % TEST_ERRORS Check both public error forms and the set detail fields.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
    assert(isempty(result));
    assert(err.status == 513 && strcmp(err.kind_name, 'invalid_input'));
    assert(strcmp(err.field, 'base'));
    assert(strcmp(err.message, ['invalid input base: ' err.reason]));
    assert(~isfield(err, 'found_value'));
    check_throw(@() ricemath.qmc.radical_inverse(uint64(5), 1), err);
    [result, err] = ricemath.qmc.shifted_lattice_point(uint64(1), uint64(8), ...
                                                    uint64([1 3]), 0.5);
    assert(isempty(result));
    assert(strcmp(err.kind_name, 'length_mismatch'));
    assert(err.expected == 2 && err.found == 1);
    assert(strcmp(err.message, 'length of shift is 1, it must be 2'));
    check_throw(@() ricemath.qmc.shifted_lattice_point(uint64(1), uint64(8), ...
                                                     uint64([1 3]), 0.5), err);
    [result, err] = ricemath.qmc.van_der_corput(uint64(1));
    assert(result == 0.5 && isempty(err));
end

function check_throw(call, expected)
    try
        call();
        error('test:missing', 'Expected a C error');
    catch caught
        assert(strcmp(caught.identifier, ['ricemath:qmc:' expected.kind_name]));
        assert(strcmp(caught.message, expected.message));
    end
end

%!test
%! test_errors();
