<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/**
 * Give the names of the functions that have no call in the wrapper and no line in the list.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 * @return list<string>
 */
function missing(array $names, string $wrapperSource, array $reasons): array
{
    $out = [];
    foreach ($names as $name) {
        if (!str_contains($wrapperSource, '$ffi->' . $name . '(') && !isset($reasons[$name])) {
            $out[] = $name;
        }
    }
    return $out;
}

/** @return list<string> */
function headerNames(string $header): array
{
    preg_match_all('/^[\w ]+?[ *]+(rm_qmc_\w+)\(/m', $header, $m);
    return $m[1];
}

$root = dirname(__DIR__, 2);
$header = (string) file_get_contents($root . '/capi/include/ricemath_qmc.h');
$wrapper = (string) file_get_contents($root . '/php/src/Qmc.php');
$reasons = [];
foreach (file($root . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if (trim($line) === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $reasons[$parts[0]] = $parts[1];
}
$names = headerNames($header);
check(count($names) > 0, 'the coverage test found no function in the C headers');
$bad = missing($names, $wrapper, $reasons);
check($bad === [], 'no wrapper call and no reason for: ' . implode(', ', $bad));
// The check itself: a function with no call and no reason is found and named.
check(missing(['rm_qmc_made_up'], $wrapper, []) === ['rm_qmc_made_up'], 'the check does not fail');
check(missing(['rm_qmc_made_up'], $wrapper, ['rm_qmc_made_up' => 'x']) === [], 'a reason is ignored');
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: $name");
}
echo 'PHP coverage: ' . count($names) . ' functions in the headers, ' . count($reasons) . " with a reason\n";
