function test_pkg(archive, out)
    % TEST_PKG Install and exercise a package without using checkout bindings.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin > 0
        check_install(archive, out);
        return
    end
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    entries = strsplit(saved_path, pathsep());
    entries = cellfun(@make_absolute_filename, entries, 'UniformOutput', false);
    path(strjoin(entries, pathsep()));
    root = pwd();
    addpath(fullfile(root, 'matlab/pkg'));
    out = tempname();
    mkdir(out);
    remove_out = onCleanup(@() rmdir(out, 's'));
    mex_file = which('ricemath_qmc_mex');
    archive = build_pkg(out, mex_file);
    assert(exist(archive, 'file') == 2);
    untar(archive, fullfile(out, 'inspect'));
    [~, name] = fileparts(archive);
    [~, name] = fileparts(name);
    package = fullfile(out, 'inspect', name);
    index = fileread(fullfile(package, 'INDEX'));
    names = ricemath_qmc_mex('functions');
    for k = 1:numel(names)
        assert(~isempty(strfind(index, ['ricemath.qmc.' names{k}])));
    end
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(package, license{1})), fileread(license{1})));
    end
    description = fileread('matlab/pkg/DESCRIPTION');
    cargo = fileread('Cargo.toml');
    version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    copyright = regexp(fileread('LICENSE-MIT'), 'Copyright[^\n]+', 'match', 'once');
    for field = {'Author', 'Maintainer'}
        assert(~isempty(strfind(description, [field{1} ': ' copyright])));
    end
    command = sprintf(['addpath(''%s''); try; test_pkg(''%s'', ''%s''); ' ...
                       'catch err; disp(err.message); exit(1); end; exit(0);'], ...
                      strrep(fullfile(root, 'matlab/tests'), char(39), [char(39) char(39)]), ...
                      strrep(archive, char(39), [char(39) char(39)]), ...
                      strrep(out, char(39), [char(39) char(39)]));
    [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                               shell_quote(command)]);
    assert(status == 0, output);
    % Given a checkout output directory, when built, then no archive is written.
    try
        build_pkg(root, mex_file);
        error('test:missing', 'Expected checkout output rejection');
    catch err
        assert(strcmp(err.identifier, 'build_pkg:output'));
    end
    clear restore_path remove_out;
end

function check_install(archive, out)
    pkg('prefix', fullfile(out, 'prefix'), fullfile(out, 'arch'));
    pkg('local_list', fullfile(out, 'packages'));
    pkg('install', '-local', archive);
    list = pkg('local_list');
    assert(strncmp(list, out, numel(out)) && exist(list, 'file') == 2);
    uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-qmc'));
    clear ricemath_qmc_mex;
    pkg('load', 'ricemath-qmc');
    installed_mex = which('ricemath_qmc_mex');
    assert(strncmp(installed_mex, out, numel(out)));
    assert(strncmp(which('ricemath.qmc.van_der_corput'), out, numel(out)));
    assert(ricemath.qmc.van_der_corput(uint64(5)) == 0.625);
    assert(isa(ricemath.qmc.van_der_corput(uint64(5), 'single'), 'single'));
    assert(~isempty(ricemath.qmc.version()));
    pkg('unload', 'ricemath-qmc');
    clear ricemath_qmc_mex;
    clear uninstall;
    assert(isempty(pkg('list', 'ricemath-qmc')));
end

function quoted = shell_quote(value)
    quote = char(39);
    quoted = [quote strrep(value, quote, [quote '"' quote '"' quote]) quote];
end

%!test
%! % Given a temporary prefix, when built and installed, then the package works alone.
%! test_pkg();
