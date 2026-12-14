function failures = run_tests()
    % RUN_TESTS Run the MATLAB/Octave binding tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice

    failures = 0;
    files = dir('matlab/tests/test_*.m');
    for k = 1:numel(files)
        [passed, total] = test(fullfile(files(k).folder, files(k).name), 'quiet');
        failures = failures + total - passed;
    end
end
