<?php

declare(strict_types=1);

namespace RiceMath\Qmc;

/** A Sobol table: caller-owned storage that the C library fills with `Qmc::sobolTableInit`. */
final class SobolTable
{
    /** @param \FFI\CData $storage an array of one `rm_qmc_sobol_table` */
    public function __construct(private readonly \FFI\CData $storage)
    {
    }

    /** Give the native storage, to pass to a C call. */
    public function handle(): \FFI\CData
    {
        return $this->storage;
    }
}
