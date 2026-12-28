Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Qmc

' Plain test program: each check throws on a fault, and the exit code is then 1.
Module Program
    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Slots(text As String) As ULong()
        If text = "-" Then Return New ULong() {}
        Return text.Split(","c).Select(Function(s) ULong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Bits(x As Double) As ULong
        Return BitConverter.DoubleToUInt64Bits(x)
    End Function

    Private Function Real(a As ULong(), i As Integer) As Double
        Return BitConverter.UInt64BitsToDouble(a(i))
    End Function

    Private Function Hex(values As IEnumerable(Of ULong)) As String
        Return String.Join(",", values.Select(Function(v) v.ToString("x", CultureInfo.InvariantCulture)))
    End Function

    ' Return the result of one call as slots, or the error status, in the record form of the replay data.
    Private Function Call1(id As Integer, f32 As Boolean, a As ULong(), ByRef status As Integer, ByRef field As String) As ULong()
        status = 0
        field = "-"
        Dim r As New List(Of ULong)
        Try
            Select Case id
                Case 0 ' numbers only, and Single
                    Dim b As UInteger = CUInt(Real(a, 1))
                    If f32 Then
                        r.Add(Bits(CDbl(Qmc.RadicalInverseF32(a(0), b))))
                    Else
                        r.Add(Bits(Qmc.RadicalInverse(a(0), b)))
                    End If
                Case 8 ' array
                    Dim n As Integer = CInt(Real(a, 1))
                    If f32 Then
                        Dim o(n - 1) As Single
                        Qmc.HaltonPoint(a(0), o)
                        r.AddRange(o.Select(Function(x) Bits(CDbl(x))))
                    Else
                        Dim o(n - 1) As Double
                        Qmc.HaltonPoint(a(0), o)
                        r.AddRange(o.Select(Function(x) Bits(x)))
                    End If
                Case 36 ' structure (record)
                    Dim x = Qmc.RadicalInverseExact(a(0), CUInt(Real(a, 1)))
                    r.AddRange({x.NumLo, x.NumHi, x.DenLo, x.DenHi})
                Case Else
                    Throw New InvalidOperationException("Unmapped function " & id)
            End Select
        Catch ex As QmcException
            status = CInt(ex.Kind) + 256 * (ex.Argument + 1)
            field = ex.Field
            Return New ULong() {}
        End Try
        Return r.ToArray()
    End Function

    Private Sub Replay(dataPath As String, root As String)
        Dim wasmSource As String = File.ReadAllText(Path.Combine(root, "wasm", "src", "lib.rs"))
        Dim catalog As String = wasmSource.Split({"names! {"}, 2, StringSplitOptions.None)(1).Split("}"c)(0)
        Dim names = Regex.Matches(catalog, "c""([a-z0-9_]+)"";").Select(Function(m) m.Groups(1).Value).ToList()
        Dim wanted As New Dictionary(Of String, Integer) From {{"radical_inverse", 0}, {"halton_point", 8}, {"radical_inverse_exact", 36}}
        For Each kv In wanted
            Check(names.IndexOf(kv.Key) = kv.Value, "The catalog has no " & kv.Key & " at place " & kv.Value)
        Next
        Dim count As Integer = 0
        Dim seen As New HashSet(Of String)
        For Each line In File.ReadLines(dataPath)
            If line.StartsWith("END ", StringComparison.Ordinal) Then Continue For
            Dim fields = line.Split(ControlChars.Tab)
            Check(fields.Length = 8 AndAlso fields(0) = "R", "Bad record " & line)
            Dim id As Integer = Integer.Parse(fields(2), CultureInfo.InvariantCulture)
            If Not wanted.ContainsValue(id) Then Continue For
            Dim f32 As Boolean = fields(1) = "f32"
            Dim status As Integer, field As String = "-"
            Dim got = Call1(id, f32, Slots(fields(4)), status, field)
            Dim want = Slots(fields(5))
            Check(status = Integer.Parse(fields(6), CultureInfo.InvariantCulture) AndAlso got.SequenceEqual(want) AndAlso field = fields(7),
                  $"{fields(3)} {names(id)} {fields(1)}: status={status} field={field} values={Hex(got)} expected={fields(5)}/{fields(6)}/{fields(7)}")
            seen.Add(fields(1) & ":" & id)
            count += 1
        Next
        Check(count > 0, "No record was replayed")
        Check(seen.Contains("f64:0") AndAlso seen.Contains("f32:0") AndAlso seen.Contains("f64:8") AndAlso seen.Contains("f64:36"),
              "A form was not replayed: " & String.Join(" ", seen))
        Console.WriteLine($"Visual Basic replay: {count} rows, exact bits")
    End Sub

    Private Sub Errors()
        Dim caught As QmcException = Nothing
        Try
            Qmc.RadicalInverse(5UL, 1UI)
        Catch e As QmcException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = QmcErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Argument = 1, "argument " & caught.Argument)
        Check(caught.Field = "base", "field " & caught.Field)
        Check(caught.Reason.Length > 0, "empty reason")
        Check(Qmc.VanDerCorput(1UL) = 0.5, "The process does not work after an error")
    End Sub

    ' Each function name of the page must be a public method of the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)(GetType(Qmc).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^\| `([A-Za-z0-9]+)` \|", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "The page names " & m.Groups(1).Value & ", the assembly has no such method")
            count += 1
        Next
        Check(count >= 25, "The page table has too few lines: " & count)
        Console.WriteLine($"Visual Basic page: {count} names exist in the assembly")
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_qmc.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("Run the tests inside the repository.")
        Return dir
    End Function

    Function Main(args As String()) As Integer
        Dim root As String = FindRoot()
        Dim data As String = If(args.Length > 0, args(0), Path.Combine(root, "target", "vb", "fixture_results.tsv"))
        Dim failed As Integer = 0
        Dim tests As New List(Of KeyValuePair(Of String, Action)) From {
            New KeyValuePair(Of String, Action)("errors", AddressOf Errors),
            New KeyValuePair(Of String, Action)("replay", Sub() Replay(data, root)),
            New KeyValuePair(Of String, Action)("page", Sub() PageNames(root))
        }
        For Each t In tests
            Try
                t.Value.Invoke()
                Console.WriteLine("ok " & t.Key)
            Catch ex As Exception
                failed += 1
                Console.Error.WriteLine("FAILED " & t.Key & ": " & ex.ToString())
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function
End Module
