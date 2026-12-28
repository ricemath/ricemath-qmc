<?php

declare(strict_types=1);

namespace RiceMath\Qmc;

/** Helpers for the generated class `Qmc`. */
final class Support
{
    private static ?\FFI $ffi = null;

    /** Give the FFI object; the library loads at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= Loader::openDefault();
    }

    /** Make a native array of `$count` items (at least one, so the pointer is never null). */
    public static function alloc(\FFI $ffi, string $type, int $count, string $field): \FFI\CData
    {
        if ($count < 0) {
            throw QmcException::argument($field, 'the length must not be negative');
        }
        return $ffi->new($type . '[' . max($count, 1) . ']');
    }

    /**
     * Copy a PHP array to a native array.
     *
     * @param array<int, int|float> $values
     */
    public static function input(\FFI $ffi, string $type, array $values, string $field): \FFI\CData
    {
        $buffer = self::alloc($ffi, $type, count($values), $field);
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = $value;
        }
        return $buffer;
    }

    /** Make a new detail structure. */
    public static function detail(\FFI $ffi): \FFI\CData
    {
        return $ffi->new('rm_qmc_error_detail[1]');
    }

    /** Throw when the code is not 0. */
    public static function check(int $code, \FFI\CData $detail): void
    {
        if ($code !== 0) {
            throw QmcException::fromDetail($code, $detail[0]);
        }
    }

    /**
     * Read `$count` items of a native array.
     *
     * @return list<int|float>
     */
    public static function toList(\FFI\CData $buffer, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = $buffer[$i];
        }
        return $list;
    }
}
