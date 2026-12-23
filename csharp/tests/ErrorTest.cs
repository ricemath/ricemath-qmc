namespace RiceMath.Qmc.Tests;

/// <summary>Input that the library rejects gives an exception with the kind and the detail fields; the process goes on.</summary>
internal static class ErrorTest
{
    internal static void Run()
    {
        var ex = Assert(() => Qmc.RadicalInverse(5, 1));
        Support.Check(ex.Kind == QmcErrorKind.InvalidInput, "base 1: kind " + ex.Kind);
        Support.Check(ex.Argument == 1, "base 1: argument " + ex.Argument);
        Support.Check(ex.Field.Length > 0 && ex.Reason.Length > 0, "detail text is empty");
        Support.Check(ex.Message.Contains("InvalidInput"), "message lacks the kind: " + ex.Message);

        var tooWide = Assert(() => Qmc.HaltonPoint(0, new double[1001]));
        Support.Check(tooWide.Kind == QmcErrorKind.InvalidInput, "dimension 1001: kind " + tooWide.Kind);

        var table = Assert(() => Qmc.SobolTableInit(65));
        Support.Check(table.Kind == QmcErrorKind.InvalidInput, "table dimension 65: kind " + table.Kind);

        // The process still works after an error.
        Support.Check(Qmc.VanDerCorput(1) == 0.5, "van der Corput of 1 is not 0.5");
        Support.Check(Qmc.Version().Length > 0, "empty version");
    }

    private static QmcException Assert(Action action)
    {
        try { action(); }
        catch (QmcException ex) { return ex; }
        throw new InvalidOperationException("no exception");
    }
}
