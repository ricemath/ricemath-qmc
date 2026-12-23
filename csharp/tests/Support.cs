namespace RiceMath.Qmc.Tests;

internal static class Support
{
    internal static string Root()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_qmc.h")))
            dir = Path.GetDirectoryName(dir);
        return dir ?? throw new InvalidOperationException("Run the tests inside the repository.");
    }

    internal static void Check(bool condition, string message)
    {
        if (!condition) throw new InvalidOperationException(message);
    }
}
