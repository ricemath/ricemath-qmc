<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Qmc\ErrorKind;
use RiceMath\Qmc\Loader;
use RiceMath\Qmc\QmcException;

$list = Loader::candidates('/x/env.so', '/x/lib/', 'f.so');
check($list === ['/x/env.so', '/x/lib' . DIRECTORY_SEPARATOR . 'f.so', 'f.so'], 'order: env, lib folder, system');
check(Loader::candidates(null, '/x/lib', 'f.so') === ['/x/lib' . DIRECTORY_SEPARATOR . 'f.so', 'f.so'], 'no env');
check(Loader::candidates('', '/x/lib', 'f.so')[0] !== '', 'empty env is ignored');

try {
    Loader::open('int f(void);', ['/no/such/dir/lib.so', 'no_such_library_name.so']);
    check(false, 'no exception');
} catch (QmcException $e) {
    check($e->kind === ErrorKind::LibraryNotLoaded, 'kind');
    check(str_contains($e->getMessage(), '/no/such/dir/lib.so'), 'names the first place');
    check(str_contains($e->getMessage(), 'no_such_library_name.so'), 'names the second place');
    check(str_contains($e->getMessage(), 'RICEMATH_QMC_LIB'), 'names the variable');
}

$lib = getenv('RICEMATH_QMC_LIB');
check(is_string($lib) && is_file($lib), 'RICEMATH_QMC_LIB must name the library');
$ffi = Loader::open((string) file_get_contents(dirname(__DIR__) . '/src/declarations.h'), ['/no/such/x.so', $lib]);
check($ffi instanceof FFI, 'a later place loads');
echo "PHP loader: ok\n";
