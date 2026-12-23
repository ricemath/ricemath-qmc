using System.Globalization;
using System.Text.RegularExpressions;

namespace RiceMath.Qmc.Tests;

/// <summary>Replays the native reference records of the repository through the public C# API, bit for bit.</summary>
internal static class ReplayTest
{
    private sealed record Outcome(int Status, ulong[] Values, string Field);

    private static ulong[] Slots(string text) =>
        text == "-" ? [] : text.Split(',').Select(s => ulong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture)).ToArray();

    private static double Real(ulong[] a, int i) => BitConverter.UInt64BitsToDouble(a[i]);

    private static int Num(ulong[] a, int i)
    {
        double v = Real(a, i);
        if (v < 0 || v > 4294967295.0 || v != Math.Round(v)) throw new InvalidOperationException("Noninteger slot " + v);
        return (int)(uint)v;
    }

    private static double[] D(ulong[] a, int s, int e) => a[s..e].Select(BitConverter.UInt64BitsToDouble).ToArray();
    private static float[] F(ulong[] a, int s, int e) => a[s..e].Select(x => (float)BitConverter.UInt64BitsToDouble(x)).ToArray();

    private static void E(List<ulong> r, double x) => r.Add(BitConverter.DoubleToUInt64Bits(x));
    private static void E(List<ulong> r, float x) => r.Add(BitConverter.DoubleToUInt64Bits(x));
    private static void E(List<ulong> r, IEnumerable<double> xs) { foreach (double x in xs) E(r, x); }
    private static void E(List<ulong> r, IEnumerable<float> xs) { foreach (float x in xs) E(r, x); }

    private static Outcome Call(int id, bool f, ulong[] a)
    {
        var r = new List<ulong>();
        // Output helpers: allocate n values, let the call fill them, then record them.
        void Pt(int n, Action<double[]> d, Action<float[]> s)
        {
            if (f) { var o = new float[n]; s(o); E(r, o); } else { var o = new double[n]; d(o); E(r, o); }
        }
        void Us(int n, Action<ulong[]> u) { var o = new ulong[n]; u(o); r.AddRange(o); }
        try
        {
            switch (id)
            {
                case 0: { uint b = (uint)Num(a, 1); if (f) E(r, Qmc.RadicalInverseF32(a[0], b)); else E(r, Qmc.RadicalInverse(a[0], b)); break; }
                case 1: if (f) E(r, Qmc.VanDerCorputF32(a[0])); else E(r, Qmc.VanDerCorput(a[0])); break;
                case 2: if (f) E(r, Qmc.UnitFromU64F32(a[0])); else E(r, Qmc.UnitFromU64(a[0])); break;
                case 3: if (f) E(r, Qmc.OwenVanDerCorputF32(a[0], a[1])); else E(r, Qmc.OwenVanDerCorput(a[0], a[1])); break;
                case 4: E(r, (double)Qmc.NthPrime((ulong)Num(a, 0))); break;
                case 5: r.Add(Qmc.Mix64(a[0])); break;
                case 6: r.Add(Qmc.DimensionSeed(a[0], (ulong)Num(a, 1))); break;
                case 7: r.Add(Qmc.OwenScrambleU64(a[0], a[1])); break;
                case 8: Pt(Num(a, 1), o => Qmc.HaltonPoint(a[0], o), o => Qmc.HaltonPoint(a[0], o)); break;
                case 9: { uint b = (uint)Num(a, 1); if (f) E(r, Qmc.ScrambledRadicalInverseF32(a[0], b, a[2])); else E(r, Qmc.ScrambledRadicalInverse(a[0], b, a[2])); break; }
                case 10: Pt(Num(a, 2), o => Qmc.ScrambledHaltonPoint(a[0], a[1], o), o => Qmc.ScrambledHaltonPoint(a[0], a[1], o)); break;
                case 11: Pt(Num(a, 2), o => Qmc.LeapedHaltonPoint(a[0], a[1], o), o => Qmc.LeapedHaltonPoint(a[0], a[1], o)); break;
                case 12: Pt(Num(a, 2), o => Qmc.OwenSobolPoint(a[0], a[1], o), o => Qmc.OwenSobolPoint(a[0], a[1], o)); break;
                case 13: Pt(Num(a, 2), o => Qmc.HammersleyPoint(a[0], a[1], o), o => Qmc.HammersleyPoint(a[0], a[1], o)); break;
                case 14: Pt(Num(a, 2), o => Qmc.HaltonPoints(a[0], (ulong)Num(a, 1), o), o => Qmc.HaltonPoints(a[0], (ulong)Num(a, 1), o)); break;
                case 15: Us(Num(a, 2), o => Qmc.KorobovGenerator(a[0], a[1], o)); break;
                case 16: Pt(Num(a, 2), o => Qmc.LatticePoint(a[0], a[1], a[3..], o), o => Qmc.LatticePoint(a[0], a[1], a[3..], o)); break;
                case 17:
                    {
                        int stop = 4 + Num(a, 3); ulong[] g = a[4..stop];
                        Pt(Num(a, 2), o => Qmc.ShiftedLatticePoint(a[0], a[1], g, D(a, stop, a.Length), o), o => Qmc.ShiftedLatticePoint(a[0], a[1], g, F(a, stop, a.Length), o));
                        break;
                    }
                case 18: Pt(Num(a, 1), o => Qmc.SobolPoint(a[0], o), o => Qmc.SobolPoint(a[0], o)); break;
                case 19: Us(Num(a, 1), o => Qmc.SobolPointU64(a[0], o)); break;
                case 20: { var t = Qmc.SobolTableInit((ulong)Num(a, 0)); Us(Num(a, 2), o => Qmc.SobolPointU64With(t, a[1], o)); break; }
                case 21: { var t = Qmc.SobolTableInit((ulong)Num(a, 0)); Pt(Num(a, 2), o => Qmc.SobolPointWith(t, a[1], o), o => Qmc.SobolPointWith(t, a[1], o)); break; }
                case 22: { var t = Qmc.SobolTableInit((ulong)Num(a, 0)); ulong c = (ulong)Num(a, 2); Pt(Num(a, 3), o => Qmc.SobolPointsWith(t, a[1], c, o), o => Qmc.SobolPointsWith(t, a[1], c, o)); break; }
                case >= 23 and <= 28:
                    {
                        ulong dim = (ulong)Num(a, 0);
                        if (f)
                        {
                            float[] p = F(a, 1, a.Length);
                            E(r, id switch { 23 => Qmc.L2StarDiscrepancySquared(p, dim), 24 => Qmc.CenteredDiscrepancySquared(p, dim), 25 => Qmc.WrapAroundDiscrepancySquared(p, dim), 26 => Qmc.MixtureDiscrepancySquared(p, dim), 27 => Qmc.SymmetricDiscrepancySquared(p, dim), _ => Qmc.UnanchoredDiscrepancySquared(p, dim) });
                        }
                        else
                        {
                            double[] p = D(a, 1, a.Length);
                            E(r, id switch { 23 => Qmc.L2StarDiscrepancySquared(p, dim), 24 => Qmc.CenteredDiscrepancySquared(p, dim), 25 => Qmc.WrapAroundDiscrepancySquared(p, dim), 26 => Qmc.MixtureDiscrepancySquared(p, dim), 27 => Qmc.SymmetricDiscrepancySquared(p, dim), _ => Qmc.UnanchoredDiscrepancySquared(p, dim) });
                        }
                        break;
                    }
                case 29 or 30:
                    {
                        int stop = 2 + Num(a, 1); ulong dim = (ulong)Num(a, 0);
                        if (f) { float[] p = F(a, 2, stop), w = F(a, stop, a.Length); E(r, id == 29 ? Qmc.WeightedL2StarDiscrepancySquared(p, dim, w) : Qmc.WeightedCenteredDiscrepancySquared(p, dim, w)); }
                        else { double[] p = D(a, 2, stop), w = D(a, stop, a.Length); E(r, id == 29 ? Qmc.WeightedL2StarDiscrepancySquared(p, dim, w) : Qmc.WeightedCenteredDiscrepancySquared(p, dim, w)); }
                        break;
                    }
                case 31 or 32:
                    {
                        int n = Num(a, 0);
                        if (f) { float[] p = F(a, 1, a.Length), w = new float[n]; E(r, w.Length >= 0 && id == 31 ? Qmc.StarDiscrepancy1d(p, w) : Qmc.StarDiscrepancy2d(p, w)); }
                        else { double[] p = D(a, 1, a.Length), w = new double[n]; E(r, id == 31 ? Qmc.StarDiscrepancy1d(p, w) : Qmc.StarDiscrepancy2d(p, w)); }
                        break;
                    }
                case 33:
                    {
                        var g = new ulong[Num(a, 1)]; int wn = Num(a, 2);
                        if (f) { var w = new float[wn]; float c = Qmc.CbcGenerator(a[0], F(a, 3, a.Length), g, w); r.AddRange(g); E(r, c); }
                        else { var w = new double[wn]; double c = Qmc.CbcGenerator(a[0], D(a, 3, a.Length), g, w); r.AddRange(g); E(r, c); }
                        break;
                    }
                case 34:
                    {
                        int stop = 2 + Num(a, 1); ulong[] g = a[2..stop];
                        if (f) E(r, Qmc.LatticeCriterion(a[0], g, F(a, stop, a.Length))); else E(r, Qmc.LatticeCriterion(a[0], g, D(a, stop, a.Length)));
                        break;
                    }
                case 35: Pt(Num(a, 2), o => Qmc.EmbeddedLatticePoint(a[0], (uint)Num(a, 1), a[3..], o), o => Qmc.EmbeddedLatticePoint(a[0], (uint)Num(a, 1), a[3..], o)); break;
                case 36: { var x = Qmc.RadicalInverseExact(a[0], (uint)Num(a, 1)); r.AddRange([x.NumLo, x.NumHi, x.DenLo, x.DenHi]); break; }
                case 37: Us(Num(a, 2), o => Qmc.EmbeddedLatticePointU64(a[0], (uint)Num(a, 1), a[3..], o)); break;
                case 38: { uint b = (uint)Num(a, 1); if (f) E(r, Qmc.PermutedRadicalInverseF32(a[0], b, a[2])); else E(r, Qmc.PermutedRadicalInverse(a[0], b, a[2])); break; }
                case 39: Pt(Num(a, 2), o => Qmc.PermutedHaltonPoint(a[0], a[1], o), o => Qmc.PermutedHaltonPoint(a[0], a[1], o)); break;
                case 40: Pt(Num(a, 2), o => Qmc.DigitalShiftSobolPoint(a[0], a[1], o), o => Qmc.DigitalShiftSobolPoint(a[0], a[1], o)); break;
                case 41: Us(Num(a, 2), o => Qmc.LmsSobolPointU64(a[0], a[1], o)); break;
                case 42: Pt(Num(a, 2), o => Qmc.LmsSobolPoint(a[0], a[1], o), o => Qmc.LmsSobolPoint(a[0], a[1], o)); break;
                case 43: Us(Num(a, 2), o => Qmc.InterlacedSobolPointU64(a[0], (uint)Num(a, 1), o)); break;
                case 44: Pt(Num(a, 2), o => Qmc.InterlacedSobolPoint(a[0], (uint)Num(a, 1), o), o => Qmc.InterlacedSobolPoint(a[0], (uint)Num(a, 1), o)); break;
                default: throw new InvalidOperationException("Unmapped function " + id);
            }
            return new Outcome(0, r.ToArray(), "-");
        }
        catch (QmcException ex)
        {
            Support.Check(ex.Message.Contains(ex.Kind.ToString()), "Incomplete error message");
            return new Outcome((int)ex.Kind + 256 * (ex.Argument + 1), [], ex.Field);
        }
    }

    internal static void Run(string[] args)
    {
        string root = Support.Root();
        string path = args.Length > 0 ? args[0] : Path.Combine(root, "target", "wasm", "fixture_results.tsv");
        string lib = File.ReadAllText(Path.Combine(root, "wasm", "src", "lib.rs"));
        string catalog = lib.Split("names! {", 2)[1].Split('}', 2)[0];
        var names = Regex.Matches(catalog, "c\"([a-z0-9_]+)\";").Select(m => m.Groups[1].Value).ToList();
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_qmc.h"));
        var cache = new Dictionary<string, Outcome>();
        var covered = new bool[2, names.Count];
        int count = 0, end = -1;
        foreach (string line in File.ReadLines(path))
        {
            Support.Check(end == -1, "Data after END");
            if (line.StartsWith("END ", StringComparison.Ordinal)) { end = int.Parse(line[4..], CultureInfo.InvariantCulture); continue; }
            string[] fields = line.Split('\t');
            Support.Check(fields.Length == 8 && fields[0] == "R", "Bad record " + line);
            int id = int.Parse(fields[2], CultureInfo.InvariantCulture);
            bool f = fields[1] == "f32";
            string key = fields[1] + ":" + id + ":" + fields[4];
            if (!cache.TryGetValue(key, out Outcome? actual)) cache[key] = actual = Call(id, f, Slots(fields[4]));
            bool same = actual.Status == int.Parse(fields[6], CultureInfo.InvariantCulture)
                && actual.Values.AsSpan().SequenceEqual(Slots(fields[5])) && actual.Field == fields[7];
            Support.Check(same, $"{fields[3]} {names[id]} {fields[1]}: status={actual.Status} field={actual.Field} values={string.Join(",", actual.Values.Select(v => v.ToString("x", CultureInfo.InvariantCulture)))} expected={fields[5]}/{fields[6]}/{fields[7]}");
            covered[f ? 1 : 0, id] = true;
            count++;
        }
        Support.Check(count > 0 && end == count, "Missing or mismatched END");
        for (int i = 0; i < names.Count; i++)
        {
            Support.Check(covered[0, i], "No f64/integer replay for " + names[i]);
            Support.Check(!header.Contains("rm_qmc_" + names[i] + "_f32(", StringComparison.Ordinal) || covered[1, i], "No f32 replay for " + names[i]);
        }
        Console.WriteLine($"C# replay: {count} rows, {cache.Count} distinct calls, both precisions, exact bits");
    }
}
