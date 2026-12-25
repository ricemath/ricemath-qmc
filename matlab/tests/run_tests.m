function failures = run_tests()
    % RUN_TESTS Run the MATLAB/Octave binding tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir('matlab/tests/test_*.m');
    assert(~isempty(files));
    for k = 1:numel(files)
        path = fullfile(files(k).folder, files(k).name);
        [passed, total] = test(path, 'quiet');
        if passed < total
            fprintf('FAILED: %s: %d of %d tests passed\n', path, passed, total);
            test(path, 'verbose');
        end
        failures = failures + max(1, total) - passed;
    end
end
