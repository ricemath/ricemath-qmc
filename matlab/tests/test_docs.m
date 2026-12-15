function test_docs()
    % TEST_DOCS Keep the example, its output and the documented API in sync.
    % Copyright (c) 2026 Kevin J. Rice
    doc = fileread('docs/matlab.md');
    script = fileread('matlab/examples/example.m');
    example = regexp(doc, '## Quick start\s+[^`]*```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(example), 'Missing MATLAB example block');
    compare_lines(example{1}, script, 'example');
    output = regexp(doc, ...
                    ['<!-- expected output of matlab/examples/example.m -->' ...
                     '\s+```text\n([\s\S]*?)```'], ...
                    'tokens', 'once');
    assert(~isempty(output), 'Missing expected output block');
    actual = evalc(script);
    compare_lines(output{1}, actual, 'output');
    % Given one changed output line, when compared, then the error names that line.
    changed = strsplit(output{1}, '\n');
    changed{2} = [changed{2} ' changed'];
    try
        compare_lines(strjoin(changed, '\n'), actual, 'output');
        error('test:missing', 'Expected a line mismatch');
    catch err
        assert(strcmp(err.identifier, 'test_docs:line'));
        assert(~isempty(strfind(err.message, 'output line 2')));
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(names), '\n');
    for k = 1:numel(names)
        assert(~isempty(strfind(doc, ['ricemath.qmc.' names{k} '('])), names{k});
        check_section(doc, names{k});
    end
    assert(~isempty(strfind(doc, '<!-- user-page -->')), 'Missing user-page marker');
    banned = {'dev-0', 'PLAN.md', 'mutants', 'route O', 'route X', ...
              'names no overlap', '## Status', '## Why this route'};
    for k = 1:numel(banned)
        assert(isempty(strfind(doc, banned{k})), ['Banned text: ' banned{k}]);
    end
end

function check_section(doc, name)
    % Given one function, when its section is read, then all 7 bold fields are present.
    tok = regexp(doc, ['### `' name '`\n([\s\S]*?)(?=\n#{1,3} |$)'], 'tokens', 'once');
    assert(~isempty(tok), ['Missing section: ' name]);
    fields = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
    for k = 1:numel(fields)
        assert(~isempty(strfind(tok{1}, ['**' fields{k} ':**'])), [name ': missing ' fields{k}]);
    end
end

function compare_lines(expected, actual, label)
    expected = strsplit(expected, '\n', 'CollapseDelimiters', false);
    actual = strsplit(actual, '\n', 'CollapseDelimiters', false);
    for k = 1:max(numel(expected), numel(actual))
        if k > min(numel(expected), numel(actual)) || ~strcmp(expected{k}, actual{k})
            error('test_docs:line', '%s line %d differs from docs/matlab.md', label, k);
        end
    end
end

%!test
%! % Given the document, when the example runs, then script, output and API agree.
%! test_docs();
