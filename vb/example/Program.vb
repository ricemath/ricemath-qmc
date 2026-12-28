Imports RiceMath.Qmc

Module Example
    Sub Main()
        Dim a(2) As Double
        Qmc.HaltonPoint(5UL, a)
        Console.WriteLine(Qmc.VanDerCorput(6UL))
    End Sub
End Module
