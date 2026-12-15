function test_replay()
    % TEST_REPLAY Compare every native fixture result through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    started = tic;
    path = getenv('RICEMATH_QMC_RESULTS');
    assert(~isempty(path), 'RICEMATH_QMC_RESULTS must name the native fixture results');
    fid = fopen(path, 'r');
    assert(fid >= 0, 'Cannot open RICEMATH_QMC_RESULTS');
    close_file = onCleanup(@() fclose(fid));
    rows = textscan(fid, '%s%s%s%s%s%s%s%s', 'Delimiter', '\t', 'Whitespace', '', ...
                    'BufSize', 1048576);
    ending = regexp(rows{1}{end}, '^END ([0-9]+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing END');
    count = str2double(ending{1});
    assert(count > 0 && numel(rows{1}) == count + 1, 'Row count differs from END');
    assert(all(strcmp(rows{1}(1:count), 'R')), 'Invalid replay marker');
    names = regexp(fileread('wasm/src/lib.rs'), 'c"([a-z0-9_]+)";', 'tokens');
    names = cellfun(@(x) x{1}, names, 'UniformOutput', false);
    ids = str2double(rows{3}(1:count));
    statuses = str2double(rows{7}(1:count));
    assert(all(ids >= 0 & ids < numel(names) & fix(ids) == ids));
    assert(all(ismember(rows{2}(1:count), {'f32', 'f64'})), 'Invalid precision');
    bad = replay_parallel(names, rows, ids, statuses);
    differences = find(bad);
    for k = 1:min(10, numel(differences))
        line = differences(k);
        fprintf('line %d %s (%s): replay difference\n', ...
                line, names{ids(line) + 1}, rows{4}{line});
    end
    fprintf('MATLAB replay: %d rows, %d errors, %d differences\n', ...
            count, sum(statuses ~= 0), numel(differences));
    bound = ricemath_qmc_mex('functions');
    assert(isequal(sort(bound), sort([names(:); {'version'; 'sobol_table_init'}])));
    assert(isempty(differences), 'Fixture replay differences');
    fprintf('MATLAB replay seconds: %.3f\n', toc(started));
end

function bad = replay_parallel(names, rows, ids, statuses)
    % Two processes share the parsed input and communicate differences through a pipe.
    child_ids = [33, 35];
    [reader, writer, status] = pipe();
    assert(status == 0, 'Cannot create replay pipe');
    [pid, message] = fork();
    assert(pid >= 0, message);
    if pid == 0
        fclose(reader);
        try
            bad = replay_partition(names, rows, ids, statuses, child_ids);
            fprintf(writer, '%d\n', find(bad));
            fclose(writer);
            exit(0);
        catch
            fclose(writer);
            exit(1);
        end
    end
    fclose(writer);
    bad = replay_partition(names, rows, ids, statuses, ...
                           setdiff(0:numel(names) - 1, child_ids));
    child_bad = fscanf(reader, '%d');
    fclose(reader);
    [waited, status] = waitpid(pid);
    assert(waited == pid && status == 0, 'Replay child failed');
    bad(child_bad) = true;
end

function bad = replay_partition(names, rows, ids, statuses, functions)
    bad = false(size(ids));
    for id = functions
        selected = find(ids == id);
        assert(~isempty(selected), 'Function without a replay line');
        % Integer exports have one C implementation for both wire precisions.
        if ismember(id, [5, 6, 7, 15, 19, 20, 37, 41, 43])
            bad(selected) = replay_function(id, names{id + 1}, rows, statuses, selected);
        else
            for precision = {'f32', 'f64'}
                indices = selected(strcmp(rows{2}(selected), precision{1}));
                bad(indices) = replay_function(id, names{id + 1}, rows, statuses, indices);
            end
        end
    end
end

function bad = replay_function(id, name, rows, statuses, indices)
    % Equal wire calls share one public-wrapper invocation; every row is compared.
    if isempty(indices)
        bad = false(0, 1);
        return
    end
    call = str2func(['ricemath.qmc.' name]);
    [inputs, first, group] = unique(rows{5}(indices));
    actual = cell(numel(inputs), 1);
    fields = cell(numel(inputs), 1);
    codes = zeros(numel(inputs), 1);
    pending = 1:numel(inputs);
    if ismember(id, [0, 1, 2, 3, 4, 5, 6, 7, 9, 38])
        valid = find(statuses(indices(first)) == 0);
        if ~isempty(valid)
            try
                actual(valid) = broadcast_results(id, call, inputs(valid), rows{2}{indices(1)});
                fields(valid) = {'-'};
            catch
                actual(valid) = {''};
                fields(valid) = {''};
                codes(valid) = -1;
            end
        end
        pending = setdiff(pending, valid);
    end
    for k = pending
        line = indices(first(k));
        row = cell(1, 5);
        row{2} = rows{2}{line};
        row{5} = inputs{k};
        try
            [actual{k}, codes(k), fields{k}] = invoke(id, row, call);
        catch
            actual{k} = '';
            fields{k} = '';
            codes(k) = -1;
        end
    end
    bad = statuses(indices) ~= codes(group) | ...
          ~strcmp(rows{6}(indices), actual(group)) | ~strcmp(rows{8}(indices), fields(group));
end

function encoded = broadcast_results(id, name, inputs, precision)
    % Scalar exports already broadcast; batch only calls whose native status is zero.
    bits = reshape(slots(strjoin(inputs, ',')), [], numel(inputs));
    args = cell(1, size(bits, 1));
    for k = 1:numel(args)
        args{k} = typecast(bits(k, :), 'double');
    end
    if id ~= 4
        args{1} = bits(1, :);
    end
    if ismember(id, [3, 7])
        args{2} = bits(2, :);
    elseif ismember(id, [9, 38])
        args{3} = bits(3, :);
    end
    if strcmp(precision, 'f32')
        args{end + 1} = 'single';
    end
    [result, err] = feval(name, args{:});
    assert(isempty(err) && numel(result) == numel(inputs), 'Scalar broadcast failed');
    text = sprintf('%016x,', result_slots(id, result));
    hex = reshape(text, 17, [])';
    encoded = cellstr(hex(:, 1:16));
end

function [actual, status, field] = invoke(id, row, name)
    args = arguments_for(id, slots(row{5}));
    if strcmp(row{2}, 'f32')
        args{end + 1} = 'single';
    else
        assert(strcmp(row{2}, 'f64'));
    end
    [result, err] = feval(name, args{:});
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
    assert(all((digits(:) >= 0 & digits(:) <= 9) | letters(:)));
    digits(letters) = digits(letters) - 39;
    assert(all(digits(:) >= 0 & digits(:) < 16));
    powers = 16.^(7:-1:0)';
    values = bitor(bitshift(uint64(sum(digits(:, 1:8) .* powers', 2)), 32), ...
                   uint64(sum(digits(:, 9:16) .* powers', 2)))';
end

function args = arguments_for(id, bits)
    values = typecast(bits, 'double');
    args = num2cell(values(1:min(4, numel(values))));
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
%! % Given native results, when replayed, then all rows agree within one minute.
%! elapsed = tic;
%! test_replay();
%! assert(toc(elapsed) < 60, 'Fixture replay must finish in under 60 seconds');

%!test
%! % Given an unset variable, when replay starts, then its diagnostic names the variable.
%! path = getenv('RICEMATH_QMC_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_QMC_RESULTS', path));
%! setenv('RICEMATH_QMC_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_QMC_RESULTS');
