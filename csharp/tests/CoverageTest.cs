using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.Qmc.Tests;

/// <summary>Every function of the C header has a C# method or a named reason in csharp/README.md.</summary>
internal static class CoverageTest
{
    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    internal static void Run()
    {
        string root = Support.Root();
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_qmc.h"));
        var functions = Regex.Matches(header, @"rm_qmc_(\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Support.Check(functions.Count > 60, "header parse found too few functions: " + functions.Count);
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var excepted = Regex.Matches(readme, @"(?m)^- `rm_qmc_(\w+)`: (\S.+)$").ToDictionary(m => m.Groups[1].Value, m => m.Groups[2].Value);
        var methods = typeof(Qmc).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        foreach (string function in functions)
        {
            string name = Pascal(function.EndsWith("_f32") ? function[..^4] : function);
            bool has = methods.Contains(name) || methods.Contains(name + "F32");
            Support.Check(has || excepted.ContainsKey(function), "rm_qmc_" + function + " has no method and no reason in csharp/README.md");
            Support.Check(!(has && excepted.ContainsKey(function)), "rm_qmc_" + function + " has a method and an exception entry");
        }
        foreach (string function in excepted.Keys)
            Support.Check(functions.Contains(function), "exception entry names a function not in the header: " + function);
    }
}
