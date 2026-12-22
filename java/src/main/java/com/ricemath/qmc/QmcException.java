package com.ricemath.qmc;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** An unsuccessful native call, including all C error detail fields.
 * Optional numeric fields are present when their bit in {@link #set()} is set.
 */
public final class QmcException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The stable C error categories. */
    public enum Kind {
        /** Successful status, used by diagnostic decoding only. */
        OK,
        /** An input is outside its domain. */
        INVALID_INPUT,
        /** An array has the wrong length. */
        LENGTH_MISMATCH,
        /** A required pointer was null. */
        NULL_POINTER,
        /** A panic was caught at the C boundary. */
        PANIC,
        /** An unrecognized native error. */
        UNKNOWN_ERROR;

        static Kind fromCode(int code) {
            return code >= 0 && code < values().length ? values()[code] : UNKNOWN_ERROR;
        }
    }

    private final Kind kind;
    private final int argument;
    private final int set;
    private final long expected;
    private final long found;
    private final long index;
    private final double expectedValue;
    private final double foundValue;
    private final String field;
    private final String reason;

    QmcException(int status, MemorySegment detail) {
        super(Kind.fromCode(status & 255) + ": " + detail.getString(48) + ": " + detail.getString(80));
        kind = Kind.fromCode(status & 255);
        argument = (status >>> 8) - 1;
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    /** @return decoded kind */
    public Kind kind() { return kind; }
    /** @return zero-based failed C argument, or -1 if unknown */
    public int argument() { return argument; }
    /** @return presence bits: expected 1, found 2, index 4, expectedValue 8, foundValue 16 */
    public int set() { return set; }
    /** @return expected unsigned integer bits */
    public long expected() { return expected; }
    /** @return found unsigned integer bits */
    public long found() { return found; }
    /** @return failed element index bits */
    public long index() { return index; }
    /** @return expected real value */
    public double expectedValue() { return expectedValue; }
    /** @return found real value */
    public double foundValue() { return foundValue; }
    /** @return core field name */
    public String field() { return field; }
    /** @return explanation of the failure */
    public String reason() { return reason; }
}
