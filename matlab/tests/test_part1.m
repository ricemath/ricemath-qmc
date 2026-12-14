function test_part1()
    % TEST_PART1 Verify scalar bindings, broadcasting, errors, and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given native Rust fixture output from one gate run, when three scalar
%! % modules run, then their typecast bits match that run exactly.
%! text = fileread(getenv('RICEMATH_QMC_RESULTS'));
%! names = {'radical_inverse', 'owen_van_der_corput', 'scrambled_radical_inverse'};
%! ids = [0, 3, 9];
%! decode = @(h) bitor(bitshift(uint64(hex2dec(h(1:8))), 32), uint64(hex2dec(h(9:16))));
%! for precision = {'f64', 'f32'}
%! for which = 1:3
%!     rows = regexp(text, sprintf('(?m)^R\t%s\t%d\t[^\n]+', precision{1}, ids(which)), 'match');
%!     assert(numel(rows) >= 12);
%!     for k = [1:10, numel(rows) - 1, numel(rows)]
%!         row = strsplit(rows{k}, sprintf('\t'));
%!         if ~strcmp(row{7}, '0')
%!             continue;
%!         end
%!         args = cellfun(decode, strsplit(row{5}, ','), 'UniformOutput', false);
%!         if which ~= 2
%!             args{2} = typecast(args{2}, 'double');
%!         end
%!         expected = typecast(decode(row{6}), 'double');
%!         if strcmp(precision{1}, 'f32') && args{1} > 2^24
%!             continue;
%!         end
%!         if strcmp(precision{1}, 'f32')
%!             args{1} = single(args{1});
%!             expected = single(expected);
%!         end
%!         actual = feval(['ricemath.qmc.' names{which}], args{:});
%!         assert(typecast(actual, 'uint8'), typecast(expected, 'uint8'));
%!     end
%! end
%! end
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
%!     fail('ricemath.qmc.van_der_corput(invalid{k})', 'Expected');
%! end
%! assert(size(ricemath.qmc.radical_inverse(zeros(0, 1), [2, 3])), [0, 2]);
%! assert(isa(ricemath.qmc.mix64(intmax('uint64')), 'uint64'));
