function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the checkout and return its path.
    % Inputs: output directory and a MEX gateway built for the installing Octave.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    root = canonicalize_file_name(root);
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    ancestor = canonicalize_file_name(ancestor);
    if strcmp(ancestor, root) || strncmp(ancestor, [root filesep()], numel(root) + 1)
        error('build_pkg:output', 'out_dir must be outside the checkout');
    end
    if exist(mex_file, 'file') == 0
        error('build_pkg:mex', 'MEX gateway not found: %s', mex_file);
    end
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    cargo_version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, cargo_version{1}), 'DESCRIPTION version differs from Cargo.toml');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-qmc-' version{1}];
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab/src/*'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_qmc_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    saved = pwd();
    restore = onCleanup(@() cd(saved));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'Cannot list generated functions');
    names = strsplit(strtrim(names), '\n');
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'Cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-qmc >> Quasi-Monte Carlo points and discrepancies\n');
    fprintf(fid, 'C library bindings\n');
    for k = 1:numel(names)
        fprintf(fid, ' ricemath.qmc.%s\n', names{k});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, name, staging);
end
