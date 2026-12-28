<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qmc.h

declare(strict_types=1);

namespace RiceMath\Qmc;

/** An exact fraction: two 128-bit whole numbers, each as two 64-bit halves with the same bits. */
final readonly class Fraction
{
    public function __construct(
        public int $numLo,
        public int $numHi,
        public int $denLo,
        public int $denHi,
    ) {
    }
}
