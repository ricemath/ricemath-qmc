function test_pkg()
    % TEST_PKG Install and exercise a package without using checkout bindings.
    % Copyright (c) 2026 Kevin J. Rice
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    addpath('matlab/pkg');
    out = tempname();
    mkdir(out);
    remove_out = onCleanup(@() rmdir(out, 's'));
    mex_file = which('ricemath_qmc_mex');
    archive = build_pkg(out, mex_file);
    assert(exist(archive, 'file') == 2);
    description = fileread('matlab/pkg/DESCRIPTION');
    cargo = fileread('Cargo.toml');
    version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    copyright = regexp(fileread('LICENSE-MIT'), 'Copyright[^\n]+', 'match', 'once');
    for field = {'Author', 'Maintainer'}
        assert(~isempty(strfind(description, [field{1} ': ' copyright])));
    end
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    restore_pkg = onCleanup(@() restore_settings(prefix, archprefix, list));
    pkg('prefix', fullfile(out, 'prefix'), fullfile(out, 'arch'));
    pkg('local_list', fullfile(out, 'packages'));
    pkg('install', '-local', archive);
    uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-qmc'));
    rmpath('matlab/src', 'matlab/generated', fileparts(mex_file));
    clear ricemath_qmc_mex;
    pkg('load', 'ricemath-qmc');
    installed_mex = which('ricemath_qmc_mex');
    assert(strncmp(installed_mex, out, numel(out)));
    assert(strncmp(which('ricemath.qmc.van_der_corput'), out, numel(out)));
    assert(ricemath.qmc.van_der_corput(uint64(5)) == 0.625);
    assert(isa(ricemath.qmc.van_der_corput(uint64(5), 'single'), 'single'));
    assert(strcmp(ricemath.qmc.version(), version{1}));
    pkg('unload', 'ricemath-qmc');
    clear ricemath_qmc_mex;
    clear uninstall;
    assert(isempty(pkg('list', 'ricemath-qmc')));
    clear restore_pkg restore_path remove_out;
end

function restore_settings(prefix, archprefix, list)
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
end

%!test
%! % Given a temporary prefix, when built and installed, then the package works alone.
%! test_pkg();
