function test_shapes()
    % TEST_SHAPES Verify slice and buffer bindings against native Rust bits.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given an unbound buffer function, when called, then it returns a column.
%! assert(size(ricemath.qmc.halton_point(5, 3)), [3, 1]);
%!test
%! % Given inconsistent slice lengths, when called, then the C identifier survives.
%! try
%!     ricemath.qmc.shifted_lattice_point(1, 8, uint64([1, 3]), 0.5);
%!     error('test:missing_error', 'Expected length mismatch');
%! catch err
%!     assert(err.identifier, 'ricemath:qmc:length_mismatch');
%! end
%!test
%! % Given valid inputs, when wrappers run, then bits equal one native Rust core run
%! % (rustc, crate 0.1.1); the rows below were emitted by that run.
%! table = ricemath.qmc.sobol_table_init(3);
%! p = [0.25,0.5,0.75,0.125];
%! rows = {
%!     'l2_star_discrepancy_squared', {p,2}, 'f64', '3fa3c38e38e38e38 ', '3d1e1c74';
%!     'centered_discrepancy_squared', {p,2}, 'f64', '3fb9a1c71c71c710 ', '3dcd0e40';
%!     'wrap_around_discrepancy_squared', {p,2}, 'f64', '3fc1b1c71c71c720 ', '3e0d8e30';
%!     'mixture_discrepancy_squared', {p,2}, 'f64', '3fc39271c71c71b0 ', '3e1c93a0';
%!     'symmetric_discrepancy_squared', {p,2}, 'f64', '3fe5438e38e38e38 ', '3f2a1c74';
%!     'unanchored_discrepancy_squared', {p,2}, 'f64', '3f8238e38e38e38e ', '3c11c71d';
%!     'weighted_l2_star_discrepancy_squared', {p,2,[0.5,1]}, 'f64', '3fb6f0e38e38e390 ', ...
%!         '3db78720';
%!     'weighted_centered_discrepancy_squared', {p,2,[0.5,1]}, 'f64', '3fb47b8e38e38e40 ', ...
%!         '3da3dc70';
%!     'star_discrepancy_1d', {p}, 'f64', '3fd0000000000000 ', '3e800000';
%!     'star_discrepancy_2d', {p}, 'f64', '3fe4000000000000 ', '3f200000';
%!     'lattice_criterion', {8,uint64([1,3]),[0.5,1]}, 'f64', '3fb1900000000000 ', '3d8c8000';
%!     'halton_point', {5,3}, 'f64', '3fe4000000000000 3fe8e38e38e38e38 3fa47ae147ae147a ', ...
%!         '3f200000 3f471c71 3d23d70a';
%!     'scrambled_halton_point', {5,7,3}, 'f64', ...
%!         '3fefd637c5e2a107 3fe1baf654c8be3d 3fa77ceb06e721b8 ', '3f7eb1be 3f0dd7b2 3d3be758';
%!     'leaped_halton_point', {5,3,3}, 'f64', ...
%!         '3fee000000000000 3fd097b425ed097b 3fbeb851eb851eb8 ', '3f700000 3e84bda1 3df5c28f';
%!     'permuted_halton_point', {5,7,3}, 'f64', ...
%!         '3fed4abb8acf5dbe 3fee5179b7726416 3fd551cfe2ff153c ', '3f6a55dc 3f728bcd 3eaa8e7f';
%!     'owen_sobol_point', {5,7,3}, 'f64', ...
%!         '3fe4682f0af7a64c 3feb6d32c584c767 3fe7320fb9c4bcea ', '3f234178 3f5b6996 3f39907d';
%!     'digital_shift_sobol_point', {5,7,3}, 'f64', ...
%!         '3fd5ea5be9f903a0 3fe145573058086b 3fe4101f8973e682 ', '3eaf52df 3f0a2ab9 3f2080fc';
%!     'lms_sobol_point', {5,7,3}, 'f64', '3fd1aec7abbf7081 3fe26992e1bf6f75 3fe1e7d0c5200852 ', ...
%!         '3e8d763d 3f134c97 3f0f3e86';
%!     'lms_sobol_point_u64', {5,7,3}, 'u64', ...
%!         '46bb1eaefdc205e8 934c970dfb7ba83c 8f3e8629004290a2 ', '';
%!     'sobol_point', {5,3}, 'f64', '3fe4000000000000 3fc0000000000000 3fd8000000000000 ', ...
%!         '3f200000 3e000000 3ec00000';
%!     'sobol_point_u64', {5,3}, 'u64', 'a000000000000000 2000000000000000 6000000000000000 ', ...
%!         '';
%!     'interlaced_sobol_point', {5,2,3}, 'f64', ...
%!         '3fe1800000000000 3fce000000000000 3fe9800000000000 ', '3f0c0000 3e700000 3f4c0000';
%!     'interlaced_sobol_point_u64', {5,2,3}, 'u64', ...
%!         '8c00000000000000 3c00000000000000 cc00000000000000 ', '';
%!     'hammersley_point', {5,8,3}, 'f64', ...
%!         '3fe4000000000000 3fe4000000000000 3fe8e38e38e38e38 ', '3f200000 3f200000 3f471c71';
%!     'halton_points', {5,3,3}, 'f64', '3fe4000000000000 3fe8e38e38e38e38 3fa47ae147ae147a ', ...
%!         '3f200000 3f471c71 3d23d70a';
%!     'korobov_generator', {3,8,3}, 'u64', ...
%!         '0000000000000001 0000000000000003 0000000000000001 ', '';
%!     'lattice_point', {5,8,uint64([1,3])}, 'f64', '3fe4000000000000 3fec000000000000 ', ...
%!         '3f200000 3f600000';
%!     'shifted_lattice_point', {5,8,uint64([1,3]),[0.25,0.5]}, 'f64', ...
%!         '3fec000000000000 3fd8000000000000 ', '3f600000 3ec00000';
%!     'embedded_lattice_point', {5,3,uint64([1,3])}, 'f64', ...
%!         '3fe4000000000000 3fec000000000000 ', '3f200000 3f600000';
%!     'embedded_lattice_point_u64', {5,3,uint64([1,3])}, 'u64', ...
%!         '0000000000000005 0000000000000007 ', '';
%!     'sobol_point_with', {table,5,3}, 'f64', ...
%!         '3fe4000000000000 3fc0000000000000 3fd8000000000000 ', '3f200000 3e000000 3ec00000';
%!     'sobol_point_u64_with', {table,5,3}, 'u64', ...
%!         'a000000000000000 2000000000000000 6000000000000000 ', '';
%!     'sobol_points_with', {table,5,2,6}, 'f64', ...
%!         ['3fe4000000000000 3fc0000000000000 3fd8000000000000 ' ...
%!         '3fd8000000000000 3fd8000000000000 3fe4000000000000'], ...
%!         '3f200000 3e000000 3ec00000 3ec00000 3ec00000 3f200000';
%!     'cbc_generator', {8,[0.5,1]}, 'f64', ...
%!         '0000000000000001 0000000000000003 3fb1900000000000', '00000001 00000003 3d8c8000';
%! };
%! decode = @(h) bitor(bitshift(uint64(hex2dec(['0' h(1:end-8)])), 32), ...
%!     uint64(hex2dec(h(end-7:end))));
%! for k = 1:size(rows, 1)
%!   for precision = 1:(1 + ~isempty(rows{k, 5}))
%!     args = rows{k, 2};
%!     if precision == 2
%!         index = 1 + isstruct(args{1});
%!         args{index} = single(args{index});
%!     end
%!     actual = feval(['ricemath.qmc.' rows{k, 1}], args{:});
%!     expected = cellfun(decode, strsplit(strtrim(rows{k, 3 + precision})))';
%!     if strcmp(rows{k, 1}, 'cbc_generator')
%!         assert(actual.generator, expected(1:2));
%!         actual = actual.criterion;
%!         expected = expected(3);
%!     end
%!     if precision == 2
%!         assert(isa(actual, 'single'));
%!         actual = uint64(typecast(actual(:), 'uint32'));
%!     elseif strcmp(rows{k, 3}, 'f64')
%!         assert(isa(actual, 'double'));
%!         actual = typecast(actual(:), 'uint64');
%!     else
%!         assert(isa(actual, 'uint64'));
%!     end
%!     assert(size(actual), [numel(expected), 1]);
%!     assert(isequal(actual, expected), rows{k, 1});
%!   end
%! end
%!test
%! % Given an invalid length, when error output is requested, then all C detail survives.
%! [value, err] = ricemath.qmc.shifted_lattice_point(1, 8, uint64([1, 3]), 0.5);
%! assert(isempty(value));
%! assert(err.status, int32(1282));
%! assert(err.expected, uint64(2)); assert(err.found, uint64(1));
%! assert(err.field, 'shift');
%! assert(~any(isfield(err, {'index', 'expected_value', 'found_value'})));
%! [value, err] = ricemath.qmc.radical_inverse(1, 1);
%! assert(isempty(value) && err.status ~= 0);
%! [value, err] = ricemath.qmc.halton_point(5, 3);
%! assert(isempty(err) && isequal(size(value), [3, 1]));
%!test
%! % Given allowed empty buffers, when called, then their column shape is retained.
%! assert(size(ricemath.qmc.korobov_generator(3, 8, 0)), [0, 1]);
%! assert(size(ricemath.qmc.halton_points(0, 3, 0)), [0, 1]);
%! t = ricemath.qmc.sobol_table_init(3);
%! assert(size(ricemath.qmc.sobol_points_with(t, 0, 0, 0)), [0, 1]);
%! [value, err] = ricemath.qmc.sobol_points_with(t, 0, 2, 5);
%! assert(isempty(value) && mod(err.status, 256) == 2);
%! [value, err] = ricemath.qmc.halton_point(1, 0);
%! assert(isempty(value) && mod(err.status, 256) == 1);
%!test
%! % Given malformed vectors or a changed table, when called, then validation rejects them.
%! t = ricemath.qmc.sobol_table_init(3);
%! t.storage(1) = bitxor(t.storage(1), uint64(1));
%! calls = {@() ricemath.qmc.sobol_point_with(t, 5, 3), ...
%!     @() ricemath.qmc.lattice_point(1, 8, ones(2)), ...
%!     @() ricemath.qmc.lattice_point(1, 8, sparse([1, 3])), ...
%!     @() ricemath.qmc.lattice_point(1, 8, [1, 3i]), ...
%!     @() ricemath.qmc.halton_point([1, 2], 3)};
%! for k = 1:numel(calls)
%!     try
%!         calls{k}();
%!         error('test:missing_error', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:qmc:invalid_input');
%!     end
%! end
%!test
%! % Given C number forms, when adapters are skipped, then each has a plain export and a reason.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status == 0);
%! header = fileread('capi/include/ricemath_qmc.h');
%! rows = strsplit(strtrim(skipped), '\n');
%! assert(numel(rows) == 18);
%! for index = 1:numel(rows)
%!     fields = strsplit(rows{index}, '\t');
%!     assert(numel(fields) == 2);
%!     assert(strcmp(fields{2}, 'the forms of this language come with its own task'));
%!     plain = regexprep(fields{1}, '_(ratio|i64)$', '');
%!     assert(~strcmp(plain, fields{1}));
%!     assert(~isempty(strfind(header, ['rm_qmc_', plain, '('])));
%! end
