Imports RiceMath.Qmc

Module Example
    Sub Main()
        Dim point(2) As Double
        Qmc.HaltonPoint(5UL, point)
        Console.WriteLine(String.Join(", ", point.Select(Function(x) x.ToString("R", Globalization.CultureInfo.InvariantCulture))))
        Try
            Qmc.RadicalInverse(5UL, 1UI)
        Catch e As QmcException
            Console.WriteLine($"{e.Kind} argument={e.Argument} field={e.Field} reason={e.Reason}")
        End Try
    End Sub
End Module
