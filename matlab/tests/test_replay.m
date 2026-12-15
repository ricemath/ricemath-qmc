function test_replay()
    % TEST_REPLAY Compare every native fixture result through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_QMC_RESULTS');
    assert(~isempty(path), 'RICEMATH_QMC_RESULTS must name the native fixture results');
    fid = fopen(path, 'r');
    assert(fid >= 0, 'Cannot open RICEMATH_QMC_RESULTS');
    close_file = onCleanup(@() fclose(fid));
    columns = textscan(fid, '%s%s%s%s%s%s%s%s', 'Delimiter', '\t', 'Whitespace', '');
    ending = regexp(columns{1}{end}, '^END ([0-9]+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing END');
    ending = str2double(ending{1});
    assert(numel(columns{1}) == ending + 1, 'Row count differs from END');
    assert(all(strcmp(columns{1}(1:ending), 'R')), 'Invalid replay marker');
    ids = str2double(columns{3}(1:ending));
    statuses = str2double(columns{7}(1:ending));
    changed = false(ending - 1, 1);
    for column = [2, 3, 5]
        changed = changed | ~strcmp(columns{column}(1:ending - 1), ...
                                    columns{column}(2:ending));
    end
    starts = [1; find(changed) + 1; ending + 1];
    names = regexp(fileread('wasm/src/lib.rs'), 'c"([a-z0-9_]+)";', 'tokens');
    names = cellfun(@(x) x{1}, names, 'UniformOutput', false);
    seen = false(size(names));
    count = ending;
    differences = 0;
    errors = sum(statuses ~= 0);
    for group = 1:numel(starts) - 1
        line = starts(group);
        range = line:starts(group + 1) - 1;
        row = cellfun(@(c) c{line}, columns, 'UniformOutput', false);
        id = ids(line);
        assert(id >= 0 && id < numel(names) && fix(id) == id);
        seen(id + 1) = true;
        try
            [actual, status, field] = invoke(id, row, names{id + 1});
            equal = statuses(range) == status & strcmp(columns{8}(range), field) & ...
                    strcmp(columns{6}(range), actual);
        catch caught
            equal = false(numel(range), 1);
            if differences < 10
                fprintf('line %d %s: %s\n', line, names{id + 1}, caught.message);
            end
        end
        bad = range(~equal);
        for index = 1:min(numel(bad), max(0, 10 - differences))
            fprintf('line %d %s (%s): replay difference\n', ...
                    bad(index), names{id + 1}, columns{4}{bad(index)});
        end
        differences = differences + numel(bad);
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
        hex = lower(dec2hex(bits, 16));
        actual = reshape([hex, repmat(',', size(hex, 1), 1)]', 1, []);
        actual(end) = [];
    end
end

function values = slots(text)
    if strcmp(text, '-')
        values = zeros(1, 0, 'uint64');
        return
    end
    hex = char(strsplit(text, ','));
    assert(size(hex, 2) == 16 && all(ismember(hex(:), '0123456789abcdef')));
    values = bitor(bitshift(uint64(hex2dec(hex(:, 1:8))), 32), ...
                   uint64(hex2dec(hex(:, 9:16))))';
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
