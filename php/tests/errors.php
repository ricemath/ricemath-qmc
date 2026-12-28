<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Qmc\ErrorKind;
use RiceMath\Qmc\Qmc;
use RiceMath\Qmc\QmcException;

function caught(callable $call): QmcException
{
    try {
        $call();
    } catch (QmcException $e) {
        return $e;
    }
    check(false, 'no exception');
}

$e = caught(static fn() => Qmc::radicalInverse(5, 1));
check($e->kind === ErrorKind::InvalidInput, 'kind');
check($e->field === 'base' && $e->reason === 'must be at least 2', 'field and reason');
check($e->argument === 1 && $e->status === 1 + 256 * 2, 'argument and status');
check(str_contains($e->getMessage(), 'invalid_input'), 'message names the kind');

$e = caught(static fn() => Qmc::lmsSobolPoint(0, 0, 1000000));
check($e->kind !== ErrorKind::LibraryNotLoaded, 'a C error has a C kind');

$e = caught(static fn() => Qmc::haltonPoint(1, -1));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'out', 'a negative length is refused in PHP');

check(Qmc::errorKindName(Qmc::INVALID_INPUT) === 'invalid_input', 'kind name');
check(Qmc::errorKind(Qmc::INVALID_INPUT) === 1, 'kind of a code');
check(Qmc::version() !== '', 'version');
check(ErrorKind::fromCode(3 + 256) === ErrorKind::NullPointer, 'decode a code');
check(ErrorKind::fromCode(99) === ErrorKind::UnknownError, 'decode an unknown code');
echo "PHP errors: ok\n";
