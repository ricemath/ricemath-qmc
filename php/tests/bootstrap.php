<?php

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    fwrite(STDERR, "PHP diagnostic: $msg in $file:$line\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Qmc\\';
    if (str_starts_with($class, $prefix)) {
        require_once dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop with exit code 1 and a message when the condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $what\n");
        exit(1);
    }
}
