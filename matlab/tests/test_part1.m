function test_part1()
    % TEST_PART1 Verify scalar bindings, broadcasting, errors, and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end
%!test
%! % Given native Rust fixture output from one gate run, when three scalar
%! % modules run, then their typecast bits match that run exactly.
%! lines = regexp(fileread(getenv('RICEMATH_QMC_RESULTS')), ...
%!     '(?m)^R\tf64\t(?:0|3|9)\t[^\n]+', 'match');
%! names = {'radical_inverse', 'owen_van_der_corput', 'scrambled_radical_inverse'};
%! ids = [0, 3, 9];
%! decode = @(h) bitor(bitshift(uint64(hex2dec(h(1:8))), 32), uint64(hex2dec(h(9:16))));
%! counts = zeros(1, 3);
%! for k = 1:numel(lines)
%!     row = strsplit(lines{k}, sprintf('\t'));
%!     if numel(row) ~= 8 || ~strcmp(row{7}, '0')
%!         continue;
%!     end
%!     which = find(ids == str2double(row{3}));
%!     if isempty(which) || counts(which) >= 12
%!         continue;
%!     end
%!     inputs = strsplit(row{5}, ',');
%!     args = cellfun(decode, inputs, 'UniformOutput', false);
%!     if which ~= 2
%!         args{2} = typecast(args{2}, 'double');
%!     end
%!     expected = typecast(decode(row{6}), 'double');
%!     actual = feval(['ricemath.qmc.' names{which}], args{:});
%!     assert(typecast(actual, 'uint64'), typecast(expected, 'uint64'));
%!     counts(which) = counts(which) + 1;
%!     if all(counts == 12)
%!         break;
%!     end
%! end
%! assert(all(counts == 12));
%!test
%! % Given column and row inputs, when expanded, then shape and scalar bits agree.
%! y = ricemath.qmc.radical_inverse(uint64([1; 2]), uint32([2, 3, 5]));
%! assert(size(y), [2, 3]);
%! for i = 1:2
%!     for j = 1:3
%!         bases = [2, 3, 5];
%!         assert(y(i, j), ricemath.qmc.radical_inverse(uint64(i), bases(j)));
%!     end
%! end
%! assert(isa(ricemath.qmc.van_der_corput(single(5)), 'single'));
%! f = ricemath.qmc.radical_inverse_exact(uint64([1, 2]), 3);
%! assert(isa(f(1).num_lo, 'uint64'));
%! assert(size(f), [1, 2]);
%!test
%! % Given an invalid base, when called, then the C kind is the identifier.
%! try
%!     ricemath.qmc.radical_inverse(1, 1);
%!     error('test:missing_error', 'Expected the C error');
%! catch err
%!     assert(err.identifier, 'ricemath:qmc:invalid_input');
%! end
%!test
%! % Given the package version and bound list, when queried, then both match.
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.qmc.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names), '\n');
%! assert(sort(ricemath_qmc_mex('functions')), sort(names(:)));
%! for k = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+qmc', [names{k} '.m']), 'file'), 2);
%! end
%!test
%! % Given a hand edit, when checked, then the generator rejects it with a diff.
%! path = 'matlab/generated/+ricemath/+qmc/version.m';
%! restore = onCleanup(@() system('python3 -I tools/matlab/gen_mex.py'));
%! fid = fopen(path, 'a');
%! fprintf(fid, '%% Hand edit\n');
%! fclose(fid);
%! [status, difference] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status ~= 0 && ~isempty(strfind(difference, 'Hand edit')));
%! clear restore;
%!test
%! % Given invalid host inputs, when converted, then they fail before the C call.
%! invalid = {-1, NaN, Inf, 1.5, 1i, sparse(1), '1', 2^64};
%! for k = 1:numel(invalid)
%!     fail = false;
%!     try
%!         ricemath.qmc.van_der_corput(invalid{k});
%!     catch err
%!         fail = strcmp(err.identifier, 'ricemath:qmc:invalid_input');
%!     end
%!     assert(fail);
%! end
%! assert(size(ricemath.qmc.radical_inverse(zeros(0, 1), [2, 3])), [0, 2]);
%! assert(isa(ricemath.qmc.mix64(intmax('uint64')), 'uint64'));
