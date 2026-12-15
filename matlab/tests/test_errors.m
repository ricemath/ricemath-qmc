function test_errors()
    % TEST_ERRORS Check both public error forms and the set detail fields.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
    assert(isempty(result));
    assert(err.status == 513 && strcmp(err.kind_name, 'invalid_input'));
    assert(strcmp(err.field, 'base'));
    assert(strcmp(err.message, ['invalid input base: ' err.reason]));
    assert(~isfield(err, 'found_value'));
    assert(isequal(sort(fieldnames(err)), ...
                   sort({'status'; 'kind_name'; 'field'; 'reason'; 'message'})));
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
    % Given a coordinate error, when either output form runs, then unset fields stay absent.
    for precision = {'double', 'single'}
        points = cast([0.5, NaN], precision{1});
        [result, err] = ricemath.qmc.centered_discrepancy_squared(points, 1);
        assert(isempty(result));
        assert(err.status == 257 && strcmp(err.kind_name, 'invalid_input'));
        assert(strcmp(err.field, 'points'));
        assert(~isfield(err, 'index') && ~isfield(err, 'found_value'));
        assert(~isfield(err, 'expected') && ~isfield(err, 'expected_value'));
        check_throw(@() ricemath.qmc.centered_discrepancy_squared(points, 1), err);
    end
    % Given a single-precision length error, when called, then its full detail survives.
    [result, err] = ricemath.qmc.shifted_lattice_point(uint64(1), uint64(8), ...
                                                       uint64([1 3]), single(0.5));
    assert(isempty(result) && err.status == 1282);
    assert(strcmp(err.field, 'shift') && isempty(err.reason));
    assert(isa(err.expected, 'uint64') && isa(err.found, 'uint64'));
    assert(err.expected == 2 && err.found == 1);
    check_throw(@() ricemath.qmc.shifted_lattice_point(uint64(1), uint64(8), ...
                                                       uint64([1 3]), single(0.5)), err);
    % Given a failed broadcast, when two outputs run, then no partial result escapes.
    [result, err] = ricemath.qmc.radical_inverse(uint64([1, 2]), [2, 1]);
    assert(isempty(result) && err.status == 513);
    [result, err] = ricemath.qmc.van_der_corput(uint64(2));
    assert(result == 0.25 && isempty(err));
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
