function test_errors()
    % TEST_ERRORS Verify both error output forms for each C error kind.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given an invalid base, when called with two outputs, then it does not throw
%! % and err holds the status, kind name, message and detail fields.
%! [r, err] = ricemath.qmc.radical_inverse(1, 1);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'base');
%! assert(err.status, 1);
%! assert(ischar(err.message) && ~isempty(err.message));
%!test
%! % Given an invalid base, when called with one output, then it throws the kind identifier.
%! try
%!     ricemath.qmc.radical_inverse(1, 1);
%!     error('test:missing_error', 'Expected the C error');
%! catch e
%!     assert(e.identifier, 'ricemath:qmc:invalid_input');
%!     assert(strncmp(e.message, 'invalid input base: ', 20));
%! end
%!test
%! % Given inconsistent slice lengths, when called with two outputs, then the
%! % length kind has the expected and found detail fields.
%! [r, err] = ricemath.qmc.shifted_lattice_point(1, 8, uint64([1, 3]), 0.5);
%! assert(isempty(r));
%! assert(err.kind_name, 'length_mismatch');
%! assert(isfield(err, 'expected') && isfield(err, 'found'));
%! assert(err.message, sprintf('length of %s is %d, it must be %d', err.field, ...
%!     err.found, err.expected));
%!test
%! % Given inconsistent slice lengths, when called with one output, then it throws.
%! try
%!     ricemath.qmc.shifted_lattice_point(1, 8, uint64([1, 3]), 0.5);
%!     error('test:missing_error', 'Expected the C error');
%! catch e
%!     assert(e.identifier, 'ricemath:qmc:length_mismatch');
%! end
%!test
%! % Given valid input, when called with two outputs, then err is empty.
%! [r, err] = ricemath.qmc.radical_inverse(5, 2);
%! assert(isempty(err));
%! assert(r, 0.625);
