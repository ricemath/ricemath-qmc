function test_replay()
    % TEST_REPLAY Compare every native fixture result through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_QMC_RESULTS');
    assert(~isempty(path), 'RICEMATH_QMC_RESULTS must name the native fixture results');
    fid = fopen(path, 'r');
    assert(fid >= 0, 'Cannot open RICEMATH_QMC_RESULTS');
    close_file = onCleanup(@() fclose(fid));
    ending = -1;
    cache = cell(2, 45);
    names = regexp(fileread('wasm/src/lib.rs'), 'c"([a-z0-9_]+)";', 'tokens');
    names = cellfun(@(x) x{1}, names, 'UniformOutput', false);
    seen = false(size(names));
    count = 0;
    differences = 0;
    errors = 0;
    while true
        text = fgetl(fid);
        if ~ischar(text)
            break
        end
        assert(ending == -1, 'Data after END');
        if strncmp(text, 'END ', 4)
            assert(~isempty(regexp(text, '^END [0-9]+$', 'once')), 'Invalid END');
            ending = str2double(text(5:end));
            continue
        end
        tabs = [0, strfind(text, char(9)), numel(text) + 1];
        assert(numel(tabs) == 9, 'Invalid replay row');
        row = cell(1, 8);
        for column = 1:8
            row{column} = text(tabs(column) + 1:tabs(column + 1) - 1);
        end
        assert(strcmp(row{1}, 'R'), 'Invalid replay marker');
        id = str2double(row{3});
        assert(id >= 0 && id < numel(names) && fix(id) == id);
        seen(id + 1) = true;
        count = count + 1;
        try
            precision = 1 + strcmp(row{2}, 'f32');
            prior = cache{precision, id + 1};
            if isempty(prior) || ~strcmp(row{5}, prior{1})
                [actual, status, field] = invoke(id, row, names{id + 1});
                prior = {row{5}, actual, status, field};
                cache{precision, id + 1} = prior;
            end
            actual = prior{2};
            status = prior{3};
            field = prior{4};
            errors = errors + (status ~= 0);
            assert(status == str2double(row{7}) && strcmp(field, row{8}));
            assert(strcmp(actual, row{6}));
        catch caught
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s (%s): %s\n', count, names{id + 1}, row{4}, caught.message);
            end
        end
    end
    fprintf('MATLAB replay: %d rows, %d errors, %d differences\n', count, errors, differences);
    assert(count > 0 && count == ending, 'Row count differs from END');
    assert(all(seen), 'Function without a replay line');
    bound = ricemath_qmc_mex('functions');
    assert(isequal(sort(bound), sort([names(:); {'version'; 'sobol_table_init'}])));
    assert(differences == 0, 'Fixture replay differences');
end

function [actual, status, field] = invoke(id, row, name)
    args = arguments_for(id, slots(row{5}));
    if strcmp(row{2}, 'f32')
        args{end + 1} = 'single';
    else
        assert(strcmp(row{2}, 'f64'));
    end
    [result, err] = feval(['ricemath.qmc.' name], args{:});
    status = 0;
    field = '-';
    if ~isempty(err)
        status = double(err.status);
        field = err.field;
    end
    bits = result_slots(id, result);
    actual = '-';
    if ~isempty(bits)
        actual = sprintf('%016x,', bits);
        actual(end) = [];
    end
end

function values = slots(text)
    if strcmp(text, '-')
        values = zeros(1, 0, 'uint64');
        return
    end
    hex = reshape([text ','], 17, [])';
    assert(all(hex(:, 17) == ','));
    digits = double(hex(:, 1:16)) - double('0');
    letters = digits >= double('a') - double('0');
    digits(letters) = digits(letters) - 39;
    assert(all(digits(:) >= 0 & digits(:) < 16));
    powers = 16.^(7:-1:0)';
    values = bitor(bitshift(uint64(digits(:, 1:8) * powers), 32), ...
                   uint64(digits(:, 9:16) * powers))';
end

function args = arguments_for(id, bits)
    values = typecast(bits, 'double');
    args = num2cell(values);
    switch id
        case {0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 18, 19, ...
              35, 36, 37, 38, 39, 40, 41, 42, 43, 44}
            args{1} = bits(1);
        case {20, 21, 22}
            args{1} = ricemath.qmc.sobol_table_init(values(1));
            args{2} = bits(2);
    end
    if ismember(id, [3, 7, 10, 11, 12, 13, 15, 39, 40, 41, 42])
        args{2} = bits(2);
    elseif ismember(id, [9, 38])
        args{3} = bits(3);
    end
    args = slice_arguments(id, bits, values, args);
end

function args = slice_arguments(id, bits, values, args)
    switch id
        case {16, 35, 37}
            size_arg = bits(2);
            if id ~= 16
                size_arg = values(2);
            end
            args = {bits(1), size_arg, bits(4:end), values(3)};
        case 17
            n = values(4);
            args = {bits(1), bits(2), bits(5:4 + n), values(5 + n:end), values(3)};
        case {23, 24, 25, 26, 27, 28}
            args = {values(2:end), values(1)};
        case {29, 30}
            n = values(2);
            args = {values(3:2 + n), values(1), values(3 + n:end)};
        case {31, 32}
            args = {values(2:end), values(1)};
        case 33
            args = {bits(1), values(4:end), values(2), values(3)};
        case 34
            n = values(2);
            args = {bits(1), bits(3:2 + n), values(3 + n:end)};
    end
end

function bits = result_slots(id, result)
    if isempty(result)
        bits = zeros(1, 0, 'uint64');
    elseif id == 36
        bits = [result.num_lo, result.num_hi, result.den_lo, result.den_hi];
    elseif id == 33
        bits = [result.generator(:)', typecast(double(result.criterion), 'uint64')];
    elseif ismember(id, [5, 6, 7, 15, 19, 20, 37, 41, 43])
        bits = result(:)';
    else
        bits = typecast(double(result(:)'), 'uint64');
    end
end

%!test
%! % Given native results, when replayed, then every row has equal bits and detail.
%! test_replay();

%!test
%! % Given an unset variable, when replay starts, then its diagnostic names the variable.
%! path = getenv('RICEMATH_QMC_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_QMC_RESULTS', path));
%! setenv('RICEMATH_QMC_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_QMC_RESULTS');
