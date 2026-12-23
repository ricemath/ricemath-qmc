using RiceMath.Qmc.Tests;

// Each test throws on a failure; the exit code is then not zero.
var tests = new (string Name, Action Run)[]
{
    ("coverage", CoverageTest.Run),
    ("errors", ErrorTest.Run),
    ("threads", ThreadTest.Run),
    ("replay", () => ReplayTest.Run(args)),
};
int failed = 0;
foreach (var (name, run) in tests)
{
    try { run(); Console.WriteLine("ok " + name); }
    catch (Exception ex) { failed++; Console.Error.WriteLine("FAILED " + name + ": " + ex); }
}
return failed == 0 ? 0 : 1;
