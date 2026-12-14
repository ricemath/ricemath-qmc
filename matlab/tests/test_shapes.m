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
