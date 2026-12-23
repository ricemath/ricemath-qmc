using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Qmc;

internal static class Loader
{
    private static int installed;

    [ModuleInitializer]
    internal static void Install()
    {
        if (Interlocked.Exchange(ref installed, 1) == 0)
            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_qmc_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_qmc_capi.dylib" : "libricemath_qmc_capi.so";

    private static string Platform
    {
        get
        {
            string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
            string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
            return os + "-" + arch;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib) return IntPtr.Zero;
        string? env = Environment.GetEnvironmentVariable("RICEMATH_QMC_LIB");
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr handle)) return handle;
            throw new DllNotFoundException($"RICEMATH_QMC_LIB is set to \"{env}\" but the file cannot be loaded; expected the file {FileName}.");
        }
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Platform, "native", FileName);
        if (NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle)) return packagedHandle;
        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr systemHandle)) return systemHandle;
        throw new DllNotFoundException($"Cannot find the library {FileName}. Set the environment variable RICEMATH_QMC_LIB to the full path of the file {FileName}.");
    }
}
