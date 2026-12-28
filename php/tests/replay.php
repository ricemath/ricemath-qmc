<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Qmc\Fraction;
use RiceMath\Qmc\Qmc;
use RiceMath\Qmc\QmcException;
use RiceMath\Qmc\SobolTable;

/** Replay the records of the native reference runner; compare the exact bits. */

function camel(string $name): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
}

function bitsOf(string $hex): int
{
    return unpack('J', hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
}

function toDouble(int $bits): float
{
    return unpack('E', pack('J', $bits))[1];
}

function fromDouble(float $x): int
{
    return unpack('J', pack('E', $x))[1];
}

/** @return list<int> */
function slots(string $text): array
{
    return $text === '-' ? [] : array_map(bitsOf(...), explode(',', $text));
}

function number(array $a, int $i): int
{
    $v = toDouble($a[$i]);
    check($v >= 0 && $v <= 4294967295.0 && $v == floor($v), "noninteger slot $v");
    return (int) $v;
}

/** @return list<float> */
function floating(array $a, int $from, ?int $to = null): array
{
    return array_map(toDouble(...), array_slice($a, $from, $to === null ? null : $to - $from));
}

function tableArgs(array $a, int $id): array
{
    $table = Qmc::sobolTableInit(number($a, 0));
    return match ($id) {
        20 => [$table, $a[1], number($a, 2)],
        21 => [$table, $a[1], number($a, 2)],
        default => [$table, $a[1], number($a, 2), number($a, 3)],
    };
}

/** Map the slots of a record to the arguments of the PHP method. */
function arguments(int $id, array $a): array
{
    switch ($id) {
        case 0: case 36: return [$a[0], number($a, 1)];
        case 1: case 2: case 5: return [$a[0]];
        case 3: case 7: return [$a[0], $a[1]];
        case 4: return [number($a, 0)];
        case 6: return [$a[0], number($a, 1)];
        case 8: case 18: case 19: return [$a[0], number($a, 1)];
        case 9: case 38: return [$a[0], number($a, 1), $a[2]];
        case 10: case 11: case 12: case 39: case 40: case 41: case 42:
        case 13: case 15: return [$a[0], $a[1], number($a, 2)];
        case 14: return [$a[0], number($a, 1), number($a, 2)];
        case 16: case 35: case 37:
            return [$a[0], $id === 16 ? $a[1] : number($a, 1), array_slice($a, 3), number($a, 2)];
        case 17:
            $stop = 4 + number($a, 3);
            return [$a[0], $a[1], array_slice($a, 4, $stop - 4), floating($a, $stop), number($a, 2)];
        case 20: case 21: case 22: return tableArgs($a, $id);
        case 23: case 24: case 25: case 26: case 27: case 28: return [floating($a, 1), number($a, 0)];
        case 29: case 30:
            $stop = 2 + number($a, 1);
            return [floating($a, 2, $stop), number($a, 0), floating($a, $stop)];
        case 31: case 32: return [floating($a, 1), number($a, 0)];
        case 33: return [$a[0], floating($a, 3), number($a, 1), number($a, 2)];
        case 34:
            $stop = 2 + number($a, 1);
            return [$a[0], array_slice($a, 2, $stop - 2), floating($a, $stop)];
        case 43: case 44: return [$a[0], number($a, 1), number($a, 2)];
    }
    check(false, "unmapped function $id");
}

/** @param list<int> $result */
function emit(array &$result, mixed $value, int $id): void
{
    if (is_array($value)) {
        foreach ($value as $x) {
            $result[] = is_float($x) ? fromDouble($x) : $x;
        }
    } elseif ($value instanceof Fraction) {
        array_push($result, $value->numLo, $value->numHi, $value->denLo, $value->denHi);
    } elseif (is_float($value)) {
        $result[] = fromDouble($value);
    } elseif (is_int($value)) {
        $result[] = $id === 4 ? fromDouble((float) $value) : $value;
    } elseif ($value instanceof \RiceMath\Qmc\CbcGeneratorResult || $value instanceof \RiceMath\Qmc\CbcGeneratorF32Result) {
        emit($result, $value->out, $id);
        emit($result, $value->criterion, $id);
    } else {
        check(false, 'unknown output');
    }
}

/** @return array{int, list<int>, string} */
function call(int $id, string $name, bool $f32, array $a): array
{
    $method = camel($name);
    if ($f32 && method_exists(Qmc::class, $method . 'F32')) {
        $method .= 'F32';
    }
    try {
        $returned = Qmc::$method(...arguments($id, $a));
        $result = [];
        emit($result, $returned, $id);
        return [0, $result, '-'];
    } catch (QmcException $e) {
        check(str_contains($e->getMessage(), $e->kind->cName()), 'incomplete error text');
        return [$e->status, [], $e->field];
    }
}

$file = $argv[1] ?? '';
check(is_file($file), 'usage: replay.php <fixture_results.tsv>');
$root = dirname(__DIR__, 2);
$lib = (string) file_get_contents($root . '/wasm/src/lib.rs');
preg_match_all('/c"([a-z0-9_]+)";/', explode('}', explode('names! {', $lib, 2)[1], 2)[0], $m);
$names = $m[1];
$header = (string) file_get_contents($root . '/capi/include/ricemath_qmc.h');
$cache = [];
$covered = [[], []];
$count = 0;
$end = -1;
$handle = fopen($file, 'rb');
while (($line = fgets($handle)) !== false) {
    $line = rtrim($line, "\n");
    check($end === -1, 'data after END');
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
        continue;
    }
    $f = explode("\t", $line);
    check(count($f) === 8 && $f[0] === 'R', "bad row $line");
    $id = (int) $f[2];
    $f32 = $f[1] === 'f32';
    $key = $f[1] . ':' . $id . ':' . $f[4];
    $cache[$key] ??= call($id, $names[$id], $f32, slots($f[4]));
    [$status, $values, $field] = $cache[$key];
    check(
        $status === (int) $f[6] && $values === slots($f[5]) && $field === $f[7],
        "{$f[3]} {$names[$id]} {$f[1]}: status=$status field=$field expected={$f[5]}/{$f[6]}/{$f[7]}",
    );
    $covered[$f32 ? 1 : 0][$id] = true;
    $count++;
}
check($count > 0 && $end === $count, 'missing or mismatched END');
foreach ($names as $i => $name) {
    check(isset($covered[0][$i]), "no f64 or integer replay for $name");
    if (str_contains($header, "rm_qmc_{$name}_f32(")) {
        check(isset($covered[1][$i]), "no f32 replay for $name");
    }
}
echo "PHP replay: $count rows, " . count($cache) . " distinct calls, both precisions, exact bits\n";
