using System.Text;

namespace RiceMath.Qmc;

/// <summary>The kind of error that the C library reports.</summary>
public enum QmcErrorKind
{
    /// <summary>An input value is not allowed.</summary>
    InvalidInput = 1,
    /// <summary>Two slices have lengths that do not fit.</summary>
    LengthMismatch = 2,
    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,
    /// <summary>The library caught an internal panic.</summary>
    Panic = 4,
    /// <summary>An error of an unknown kind.</summary>
    UnknownError = 5,
}

/// <summary>The one exception of the library. It holds the error kind and the fields of the C error detail.</summary>
public sealed class QmcException : Exception
{
    /// <summary>The error kind.</summary>
    public QmcErrorKind Kind { get; }
    /// <summary>Zero-based position of the failed argument, or -1 when the library names none.</summary>
    public int Argument { get; }
    /// <summary>Bit set of the detail values that are present (1 expected, 2 found, 4 index, 8 expected value, 16 found value).</summary>
    public uint Set { get; }
    /// <summary>Expected integer, valid when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }
    /// <summary>Found integer, valid when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }
    /// <summary>Index of the bad element, valid when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }
    /// <summary>Expected real value, valid when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }
    /// <summary>Found real value, valid when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }
    /// <summary>Name of the field of the core library that failed.</summary>
    public string Field { get; }
    /// <summary>Short reason text.</summary>
    public string Reason { get; }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static QmcErrorKind KindOf(int status)
    {
        int kind = status & 255;
        return kind >= 1 && kind <= 5 ? (QmcErrorKind)kind : QmcErrorKind.UnknownError;
    }

    internal static unsafe QmcException From(int status, Detail* d)
    {
        string field = Text(new ReadOnlySpan<byte>(d->Field, 32));
        string reason = Text(new ReadOnlySpan<byte>(d->Reason, 128));
        var kind = KindOf(status);
        var text = new StringBuilder().Append(kind).Append(": ").Append(field).Append(": ").Append(reason);
        if ((d->Set & 1) != 0) text.Append(" expected=").Append(d->Expected);
        if ((d->Set & 2) != 0) text.Append(" found=").Append(d->Found);
        if ((d->Set & 4) != 0) text.Append(" index=").Append(d->Index);
        if ((d->Set & 8) != 0) text.Append(" expectedValue=").Append(d->ExpectedValue);
        if ((d->Set & 16) != 0) text.Append(" foundValue=").Append(d->FoundValue);
        return new QmcException(text.ToString(), kind, (int)((uint)status >> 8) - 1, d->Set, d->Expected, d->Found,
            d->Index, d->ExpectedValue, d->FoundValue, field, reason);
    }

    private QmcException(string message, QmcErrorKind kind, int argument, uint set, ulong expected, ulong found,
        ulong index, double expectedValue, double foundValue, string field, string reason) : base(message)
    {
        Kind = kind; Argument = argument; Set = set; Expected = expected; Found = found; Index = index;
        ExpectedValue = expectedValue; FoundValue = foundValue; Field = field; Reason = reason;
    }
}
