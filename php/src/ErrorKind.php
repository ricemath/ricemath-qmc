<?php

declare(strict_types=1);

namespace RiceMath\Qmc;

/** The kind of an error. Cases 1 to 5 are the kinds of the C library. */
enum ErrorKind: int
{
    case LibraryNotLoaded = 0;
    case InvalidInput = 1;
    case LengthMismatch = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;

    /** Give the kind of a C error code (the kind is the low 8 bits). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 0xFF) ?? self::UnknownError;
    }

    /** Give the stable C name, such as `invalid_input`. */
    public function cName(): string
    {
        return strtolower((string) preg_replace('/(?<!^)[A-Z]/', '_$0', $this->name));
    }
}
