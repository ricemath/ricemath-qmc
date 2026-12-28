<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qmc.h

declare(strict_types=1);

namespace RiceMath\Qmc;

/** The result of one call with several outputs. */
final readonly class CbcGeneratorF32Result
{
    public function __construct(
        public array $out,
        public float $criterion,
    ) {
    }
}
