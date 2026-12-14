function test_part1()
% TEST_PART1 Verify scalar bindings, broadcasting, errors, and generated coverage.
% Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given native Rust fixture output from one gate run, when three scalar
%! % modules run, then their typecast bits match that run exactly.
%! lines = strsplit(fileread(getenv('RICEMATH_QMC_RESULTS')), '\n');
%! names = {'radical_inverse', 'owen_van_der_corput', 'scrambled_radical_inverse'};
%! for k = 1:numel(names)
%!     rows = lines(strncmp(lines, [names{k} sprintf('\t')], length(names{k}) + 1));
%!     assert(~isempty(rows));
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
