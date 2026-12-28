<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/** Run each php block of the page that has a text block after it, and compare the output. */
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page still says: in preparation');
preg_match_all('/```php\n(.*?)```\n\nIt prints:\n\n```text\n(.*?)```/s', $page, $blocks, PREG_SET_ORDER);
check(count($blocks) >= 2, 'the page needs the example and the error example, each with its output');
$dir = sys_get_temp_dir() . '/qmc-page-' . getmypid();
mkdir($dir);
$root = dirname(__DIR__);
foreach ($blocks as $i => [, $code, $expected]) {
    $code = str_replace("require 'vendor/autoload.php';", "require '$root/tests/bootstrap.php';", $code);
    file_put_contents("$dir/example$i.php", $code);
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', "$dir/example$i.php"];
    $p = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    proc_close($p);
    unlink("$dir/example$i.php");
    check($err === '' && $out === $expected, "example $i: output differs. got:\n$out$err\nexpected:\n$expected");
}
rmdir($dir);
echo 'PHP page: ' . count($blocks) . " examples ran, output as written\n";
