namespace RiceMath.Qmc.Tests;

/// <summary>Four threads call the library at the same time and get the single-thread results.</summary>
internal static class ThreadTest
{
    internal static void Run()
    {
        const int count = 2000;
        var expected = new double[count][];
        for (int i = 0; i < count; i++) { expected[i] = new double[5]; Qmc.SobolPoint((ulong)i, expected[i]); }
        var table = Qmc.SobolTableInit(5);
        var errors = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            try
            {
                var buffer = new double[5];
                for (int round = 0; round < 5; round++)
                    for (int i = 0; i < count; i++)
                    {
                        Qmc.SobolPointWith(table, (ulong)i, buffer);
                        if (!buffer.AsSpan().SequenceEqual(expected[i])) throw new InvalidOperationException($"thread {t}: point {i} differs");
                    }
            }
            catch (Exception ex) { lock (errors) errors.Add(ex.Message); }
        })).ToList();
        foreach (var thread in threads) thread.Start();
        foreach (var thread in threads) thread.Join();
        Support.Check(errors.Count == 0, string.Join("; ", errors));
    }
}
