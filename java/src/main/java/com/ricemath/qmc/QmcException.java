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

    /** Native kind detail. */
    private final Kind kind;
    /** Native argument detail. */
    private final int argument;
    /** Native set detail. */
    private final int set;
    /** Native expected detail. */
    private final long expected;
    /** Native found detail. */
    private final long found;
    /** Native index detail. */
    private final long index;
    /** Native expectedValue detail. */
    private final double expectedValue;
    /** Native foundValue detail. */
    private final double foundValue;
    /** Native field detail. */
    private final String field;
    /** Native reason detail. */
    private final String reason;

    private static String message(int status, MemorySegment detail) {
        int present = detail.get(ValueLayout.JAVA_INT, 4);
        StringBuilder text = new StringBuilder(Kind.fromCode(status & 255).toString());
        text.append(": ").append(detail.getString(48)).append(": ").append(detail.getString(80));
        if ((present & 1) != 0) text.append(" expected=").append(Long.toUnsignedString(detail.get(ValueLayout.JAVA_LONG, 8)));
        if ((present & 2) != 0) text.append(" found=").append(Long.toUnsignedString(detail.get(ValueLayout.JAVA_LONG, 16)));
        if ((present & 4) != 0) text.append(" index=").append(Long.toUnsignedString(detail.get(ValueLayout.JAVA_LONG, 24)));
        if ((present & 8) != 0) text.append(" expectedValue=").append(detail.get(ValueLayout.JAVA_DOUBLE, 32));
        if ((present & 16) != 0) text.append(" foundValue=").append(detail.get(ValueLayout.JAVA_DOUBLE, 40));
        return text.toString();
    }

    QmcException(int status, MemorySegment detail) {
        super(message(status, detail));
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

    /** Return decoded kind.
     * @return decoded kind
     */
    public Kind kind() { return kind; }
    /** Return zero-based failed C argument, or -1 if unknown.
     * @return zero-based failed C argument, or -1 if unknown
     */
    public int argument() { return argument; }
    /** Return presence bits: expected 1, found 2, index 4, expectedValue 8, foundValue 16.
     * @return presence bits: expected 1, found 2, index 4, expectedValue 8, foundValue 16
     */
    public int set() { return set; }
    /** Return expected unsigned integer bits.
     * @return expected unsigned integer bits
     */
    public long expected() { return expected; }
    /** Return found unsigned integer bits.
     * @return found unsigned integer bits
     */
    public long found() { return found; }
    /** Return failed element index bits.
     * @return failed element index bits
     */
    public long index() { return index; }
    /** Return expected real value.
     * @return expected real value
     */
    public double expectedValue() { return expectedValue; }
    /** Return found real value.
     * @return found real value
     */
    public double foundValue() { return foundValue; }
    /** Return core field name.
     * @return core field name
     */
    public String field() { return field; }
    /** Return explanation of the failure.
     * @return explanation of the failure
     */
    public String reason() { return reason; }
}
