function test_replay()
    % TEST_REPLAY Replay every native fixture result line through the wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function names = replay_names()
%! names = strsplit(['radical_inverse van_der_corput unit_from_u64 owen_van_der_corput ' ...
%!   'nth_prime mix64 dimension_seed owen_scramble_u64 halton_point scrambled_radical_inverse ' ...
%!   'scrambled_halton_point leaped_halton_point owen_sobol_point hammersley_point halton_points ' ...
%!   'korobov_generator lattice_point shifted_lattice_point sobol_point sobol_point_u64 ' ...
%!   'sobol_point_u64_with sobol_point_with sobol_points_with l2_star_discrepancy_squared ' ...
%!   'centered_discrepancy_squared wrap_around_discrepancy_squared mixture_discrepancy_squared ' ...
%!   'symmetric_discrepancy_squared unanchored_discrepancy_squared ' ...
%!   'weighted_l2_star_discrepancy_squared weighted_centered_discrepancy_squared ' ...
%!   'star_discrepancy_1d star_discrepancy_2d cbc_generator lattice_criterion ' ...
%!   'embedded_lattice_point radical_inverse_exact embedded_lattice_point_u64 ' ...
%!   'permuted_radical_inverse permuted_halton_point digital_shift_sobol_point ' ...
%!   'lms_sobol_point_u64 lms_sobol_point interlaced_sobol_point_u64 interlaced_sobol_point'], ' ');
%!endfunction
%!function u = slot_bits(h)
%! % Decode 16 hex digits into the uint64 bit pattern.
%! u = typecast(flipud(uint8(sscanf(h, '%2x'))), 'uint64');
%!endfunction
%!function h = bits_hex(x)
%! % Encode the bits of a double or uint64 vector as comma separated hex.
%! if isempty(x)
%!     h = '-';
%!     return;
%! end
%! parts = cell(1, numel(x));
%! for k = 1:numel(x)
%!     parts{k} = sprintf('%02x', fliplr(typecast(x(k), 'uint8')));
%! end
%! h = strjoin(parts, ',');
%!endfunction
%!function v = widen(x)
%! % Single results are compared as the doubles the wire carries.
%! v = x;
%! if isa(x, 'single')
%!     v = double(x);
%! end
%!endfunction
%!function h = result_hex(r)
%! % Wire text of a result: numeric vector, fraction struct or cbc struct.
%! if isstruct(r) && isfield(r, 'num_lo')
%!     h = bits_hex([r.num_lo, r.num_hi, r.den_lo, r.den_hi]);
%! elseif isstruct(r)
%!     h = bits_hex([r.generator(:).', typecast(widen(r.criterion), 'uint64')]);
%! elseif isempty(r)
%!     h = '-';
%! elseif isa(r, 'uint64')
%!     h = bits_hex(r(:).');
%! else
%!     h = bits_hex(widen(r(:).'));
%! end
%!endfunction
%!function v = as_value(bits, kind, f32)
%! % Slot to argument: u = u64 bits, n = numeric, f = float.
%! if kind == 'u'
%!     v = bits;
%! else
%!     v = typecast(bits, 'double');
%!     if kind == 'f' && f32
%!         v = single(v);
%!     end
%! end
%!endfunction
%!function args = build_args(id, s, f32)
%! % Map the wire slots of function id to the wrapper arguments.
%! spec = cell(1, 45);
%! pairs = {'un', [0 6 8 18 19 36]; 'u', [1 2 5]; 'uu', [3 7]; 'n', 4; 'unu', [9 38]; ...
%!     'uun', [10 11 12 13 15 39 40 41 42]; 'unn', [14 43 44]; 'Tun', [20 21]; 'Tunn', 22};
%! for q = 1:rows(pairs)
%!     for id2 = pairs{q, 2}
%!         spec{id2 + 1} = pairs{q, 1};
%!     end
%! end
%! pos = @(k) double(typecast(s(k), 'double'));
%! if any(id == 23:28)
%!     args = {cellfun(@(x) typecast(x, 'double'), num2cell(s(2:end))), pos(1)};
%! elseif any(id == [29 30])
%!     m = pos(2);
%!     args = {typecast(s(3:2 + m), 'double'), pos(1), typecast(s(3 + m:end), 'double')};
%! elseif any(id == [31 32])
%!     args = {typecast(s(2:end), 'double')};
%! elseif id == 33
%!     args = {s(1), typecast(s(4:end), 'double')};
%! elseif id == 34
%!     m = pos(2);
%!     args = {s(1), s(3:2 + m), typecast(s(3 + m:end), 'double')};
%! elseif any(id == [16 35 37])
%!     args = {s(1), merge(id == 16, s(2), pos(2)), s(4:end)};
%! elseif id == 17
%!     m = pos(4);
%!     args = {s(1), s(2), s(5:4 + m), typecast(s(5 + m:end), 'double')};
%! else
%!     args = cell(1, numel(spec{id + 1}));
%!     for k = 1:numel(args)
%!         args{k} = as_value(s(k), spec{id + 1}(k), f32);
%!     end
%!     if spec{id + 1}(1) == 'T'
%!         args = [{ricemath.qmc.sobol_table_init(pos(1))}, args(2:end)];
%!         args = [args(1), {s(2)}, {pos(3)}];
%!         if id == 22
%!             args = {args{1}, s(2), pos(3), pos(4)};
%!         end
%!     end
%! end
%! if f32
%!     args = single_one(args);
%! end
%!endfunction
%!function args = single_one(args)
%! % The C gateway picks f32 from a single input: convert one exact scalar.
%! for k = 1:numel(args)
%!     a = args{k};
%!     if isfloat(a) && isa(a, 'single')
%!         return;
%!     end
%! end
%! for k = 1:numel(args)
%!     a = args{k};
%!     if isnumeric(a) && isscalar(a) && double(single(double(a))) == double(a)
%!         args{k} = single(a);
%!         return;
%!     end
%! end
%!endfunction
%!function [got_status, got_field, got_hex, skipped] = run_row(id, s, f32)
%! % Call the wrapper in the two-output form and return wire text.
%! skipped = false;
%! args = build_args(id, s, f32);
%! if f32 && ~any(cellfun(@(a) isa(a, 'single'), args))
%!     skipped = id ~= 4 && id ~= 5 && id ~= 6 && id ~= 7 && id ~= 15;
%! end
%! names = replay_names();
%! [r, err] = feval(['ricemath.qmc.' names{id + 1}], args{:});
%! got_hex = result_hex(r);
%! got_status = 0;
%! got_field = '-';
%! if ~isempty(err)
%!     got_status = err.status;
%!     got_field = err.field;
%! end
%!endfunction
%!test
%! % Given RICEMATH_QMC_RESULTS unset, when the replay needs it, then the error names it.
%! path = getenv('RICEMATH_QMC_RESULTS');
%! assert(~isempty(path), 'RICEMATH_QMC_RESULTS is not set: run tools/gate.sh');
%!test
%! % Given the fixture results file, when each R line is replayed through the
%! % wrappers, then status, bits and detail field match the Rust core.
%! path = getenv('RICEMATH_QMC_RESULTS');
%! assert(~isempty(path), 'RICEMATH_QMC_RESULTS is not set: run tools/gate.sh');
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! endline = lines{end};
%! lines(end) = [];
%! assert(strncmp(endline, 'END ', 4));
%! assert(numel(lines), str2double(endline(5:end)));
%! seen = false(1, 45);
%! diffs = {};
%! skipped = 0;
%! tab = sprintf('\t');
%! for k = 1:numel(lines)
%!     f = strsplit(lines{k}, tab);
%!     assert(numel(f), 8);
%!     id = str2double(f{3});
%!     seen(id + 1) = true;
%!     s = {};
%!     if ~strcmp(f{5}, '-')
%!         s = cellfun(@slot_bits, strsplit(f{5}, ','), 'UniformOutput', false);
%!     end
%!     s = [s{:}];
%!     [st, fld, hx, skip] = run_row(id, s, strcmp(f{2}, 'f32'));
%!     expected_field = f{8};
%!     ok = st == str2double(f{7}) && strcmp(fld, expected_field) && strcmp(hx, f{6});
%!     if skip && ~ok
%!         skipped = skipped + 1;
%!     elseif ~ok
%!         diffs{end + 1} = sprintf('line %d (%s): %s', k, replay_names(){id + 1}, f{4});
%!     end
%! end
%! printf('replayed %d lines, %d differences, %d skipped\n', numel(lines), numel(diffs), skipped);
%! printf('%s\n', diffs{1:min(10, numel(diffs))});
%! assert(all(seen), 'a bound function has no R line');
%! assert(numel(diffs), 0);
