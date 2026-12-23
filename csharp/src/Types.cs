using System.Runtime.InteropServices;

namespace RiceMath.Qmc;

/// <summary>An exact fraction of two 128-bit integers, each given as a low and a high 64-bit word.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Fraction(ulong NumLo, ulong NumHi, ulong DenLo, ulong DenHi);

/// <summary>A Sobol direction table made by <see cref="Qmc.SobolTableInit"/>. Many threads may read one table.</summary>
public sealed class SobolTable
{
    internal readonly ulong[] Storage = new ulong[4097];
}

public static unsafe partial class Qmc
{
    /// <summary>The largest dimension of a Sobol table.</summary>
    public const int SobolTableCapacity = 64;

    static Qmc() => Loader.Install();

    private static void Check(int status, Detail* detail)
    {
        if (status != 0) throw QmcException.From(status, detail);
    }
}
