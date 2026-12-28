<?php

declare(strict_types=1);

namespace RiceMath\Qmc;

/** The one exception of this package. It has the fields of the C error detail. */
final class QmcException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $detailText,
        public readonly int $status = 0,
        public readonly int $argument = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $set = 0,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($kind->cName() . ': ' . $detailText, $status);
    }

    /** Make an exception from the C error detail structure and the return code. */
    public static function fromDetail(int $code, \FFI\CData $detail): self
    {
        $set = (int) $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $kind = ErrorKind::fromCode($code);
        return new self(
            $kind,
            trim($field . ': ' . $reason, ': '),
            $code,
            intdiv($code, 256) - 1,
            $field,
            $reason,
            $set,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }

    /** Make an exception for a fault found in PHP before the C call. */
    public static function argument(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, $field . ': ' . $reason, 1, -1, $field, $reason);
    }
}
