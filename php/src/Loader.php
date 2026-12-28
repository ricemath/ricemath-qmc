<?php

declare(strict_types=1);

namespace RiceMath\Qmc;

/** Find and open the C library. */
final class Loader
{
    /** Give the file name of the library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_qmc_capi.dylib',
            'Windows' => 'ricemath_qmc_capi.dll',
            default => 'libricemath_qmc_capi.so',
        };
    }

    /**
     * Give the places to try, in order: RICEMATH_QMC_LIB, the lib folder, the system search.
     *
     * @return list<string>
     */
    public static function candidates(?string $env, string $libDir, string $file): array
    {
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = rtrim($libDir, '/\\') . DIRECTORY_SEPARATOR . $file;
        $list[] = $file;
        return $list;
    }

    /**
     * Open the first library that loads. The error names each place that was tried.
     *
     * @param list<string> $candidates
     */
    public static function open(string $declarations, array $candidates): \FFI
    {
        $tried = [];
        foreach ($candidates as $path) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new QmcException(
            ErrorKind::LibraryNotLoaded,
            'the C library did not load; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_QMC_LIB to the full path of the library, and set ffi.enable.',
        );
    }

    /** Open the library with the standard order. */
    public static function openDefault(): \FFI
    {
        $env = getenv('RICEMATH_QMC_LIB');
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $libDir = dirname(__DIR__) . '/lib';
        return self::open(
            $declarations,
            self::candidates($env === false ? null : $env, $libDir, self::fileName()),
        );
    }
}
