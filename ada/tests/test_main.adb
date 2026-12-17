with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Ricemath_Qmc;
with Ricemath_Qmc.Generic_Float_Helpers;
with Fixtures;
with Discrepancy_Tests;
with Periodic_Tests;
with Lattice_Tests;
with Radical_Tests;
with Owen_Sobol_Tests;
with Permuted_Tests;
with Sobol_Tests;
with Doc_Tests;
with Interfaces;
with Ada.Exceptions;

procedure Test_Main with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;

   package Float_Constants is new Ricemath_Qmc.Generic_Constants (Float);
   package Long_Float_Constants is new Ricemath_Qmc.Generic_Constants (Long_Float);
   package Float_Helpers is new Ricemath_Qmc.Generic_Float_Helpers (Float);
   package Long_Helpers is new Ricemath_Qmc.Generic_Float_Helpers (Long_Float);
   use AUnit.Assertions;
   use Ricemath_Qmc;

   --  Reads the version line of Cargo.toml (the gate runs at the repository root).
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Ada.Text_IO.Close (File);
               return Ada.Strings.Fixed.Trim (Line (11 .. Line'Last), Ada.Strings.Both)
                 (2 .. Line'Last - 11);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Message (Invalid_Input_Error ("base", "x")) = "invalid input base: x",
              "invalid input text");
      Assert (Message (Length_Mismatch_Error ("generator", 3, 2))
              = "length of generator is 2, it must be 3",
              "length mismatch text");
      Assert (Message (Length_Mismatch_Error ("n", 1000, 0))
              = "length of n is 0, it must be 1000",
              "length mismatch text, zero");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust_Max : constant Natural := Natural'Value ("1000");  --  MAX_DIMENSION in src/halton.rs
   begin
      Assert (Max_Dimension = Rust_Max, "Max_Dimension");
      Assert (Float_Constants.Max_Dimension_Real = Float (Rust_Max), "Float constant");
      Assert (Long_Float_Constants.Max_Dimension_Real = Long_Float (Rust_Max),
              "Long_Float constant");
   end Test_Constants;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Name_Of (Index : Positive) return String
      is (case Index is
            when 1 => "cases.tsv",
            when 2 => "discrepancy.tsv",
            when 3 => "discrepancy_f32.tsv",
            when 4 => "integers.tsv",
            when 5 => "points.tsv",
            when 6 => "points_f32.tsv",
            when others => "sets.tsv");
   begin
      --  The header of each file states the row count that the Go reader gives.
      for Index in 1 .. 7 loop
         declare
            Name  : constant String := Name_Of (Index);
            Table : constant Fixtures.Table := Fixtures.Read (Name);
         begin
            Assert (Table.Header_Rows > 0, Name & ": no row count in header");
            Assert (Natural (Table.Rows.Length) = Table.Header_Rows,
                    Name & ": row count differs from header");
         end;
      end loop;
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File   : Ada.Text_IO.File_Type;
      Raised : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad_row.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Table : constant Fixtures.Table :=
              Fixtures.Read ("bad_row.tsv", "target/ada/");
         begin
            Assert (Table.Rows.Is_Empty, "unreachable");
         end;
      exception
         when E : Fixtures.Fixture_Error =>
            Raised := True;
            Assert (Ada.Exceptions.Exception_Message (E) = "bad_row.tsv:4: bad row",
                    "message must name the line");
      end;
      Assert (Raised, "bad row must raise");
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := Fixtures.Num ("inf");
   begin
      Assert (Fixtures.Num ("nan") /= Fixtures.Num ("nan"), "nan");
      Assert (Inf > Long_Float'Last and then Fixtures.Num ("-inf") = -Inf, "inf");
      Assert (Fixtures.Num ("0.5") = 0.5, "decimal");
      Assert (not Fixtures.Bit_Equal (0.0, -0.0), "signed zeros have distinct bits");
      Assert (Fixtures.Bit_Equal (Fixtures.Num ("nan"), Fixtures.Num ("nan")),
              "identical NaN bits compare equal");
      Assert (not Fixtures.Within (Fixtures.Num ("nan"), 1.0), "nan is outside");
      Assert (Fixtures.Within (0.5, 1.0) and then Fixtures.Bit_Equal (1.0, 1.0), "bounds");
   end Test_Numbers;

   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check (Got, Want : Long_Float) is
      begin
         Assert (Got = Want, "Float trait constant");
      end Check;
   begin
      Check (Long_Float (Float_Helpers.Mantissa_Digits), 24.0);
      Check (Long_Float (Long_Helpers.Mantissa_Digits), 53.0);
      Check (Long_Float (Float_Helpers.Least_Position), 149.0);
      Check (Long_Float (Long_Helpers.Least_Position), 1074.0);
      Check (Long_Float (Float_Helpers.Zero), 0.0);
      Check (Long_Float (Float_Helpers.One), 1.0);
      Check (Long_Float (Float_Helpers.Half), 0.5);
      Assert (Float_Helpers.Epsilon = 2.0 ** (-23), "f32 epsilon");
      Assert (Long_Helpers.Epsilon = 2.0 ** (-52), "f64 epsilon");
      Assert (Long_Helpers.Times_Pow2_Neg (1.0, 130) = 2.0 ** (-130), "pow2 130");
      Assert (Float_Helpers.Times_Pow2_Neg (3.0, 5) = 3.0 / 32.0, "pow2 5");
      Assert (Long_Helpers.From_U64 (Interfaces.Unsigned_64'Last) = 2.0 ** 64,
              "u64 rounds to 2**64");
      Assert (Long_Helpers.From_U64 (Interfaces.Shift_Left (1, 53)) = 2.0 ** 53, "Go integer conversion");
      Assert (Long_Helpers.Times_Pow2_Neg (3.0, 1) = 1.5, "Go power of two");
      Assert (Long_Helpers.Times_Pow2_Neg (1.0, 64) = 2.0 ** (-64), "Go power 64");
      Assert (Float_Helpers.Times_Pow2_Neg (5.0, 130) = Float'Scaling (5.0, -130),
              "Go subnormal product");
      Assert (Long_Helpers.Times_Pow2_Neg (7.0, 0) = 7.0, "Go power zero");
      Assert (Float_Helpers.Is_NaN (Float_Helpers.From_F64 (Fixtures.Num ("nan"))),
              "narrow NaN");
      Assert (not Float_Helpers.Is_Finite (Float_Helpers.From_F64 (Fixtures.Num ("inf"))),
              "narrow infinity");
      Assert (Float_Helpers.From_F64 (0.1) = Float (0.1), "narrowing");
      Assert (Long_Helpers.Is_NaN (Fixtures.Num ("nan")), "is nan");
      Assert (not Long_Helpers.Is_Finite (Fixtures.Num ("inf")), "inf not finite");
      Assert (Long_Helpers.Is_Finite (1.0) and then Long_Helpers.Absolute (-2.0) = 2.0,
              "finite and abs");
      Assert (Float_Helpers.To_F64 (0.5) = 0.5, "to f64");
   end Test_Helpers;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ada.Strings.Unbounded;
      Data : Fixtures.Table := Fixtures.Read ("points.tsv");
      Counts : Fixtures.Report;
      Mode : Natural := 0;
      Eps : Long_Float := Long_Helpers.Epsilon;
      Raised : Boolean;
      procedure Evaluate
        (Row : String; Reverse_Order : Boolean; Value : out Long_Float;
         Code : out Unbounded_String)
      is
      begin
         Code := Null_Unbounded_String;
         Value := 0.0;
         if Data.Columns.Contains ("error") and then
           Fixtures.Field (Row, Fixtures.Column (Data, "error")) /= "-"
         then
            Code := To_Unbounded_String
              (Fixtures.Field (Row, Fixtures.Column (Data, "error")));
            if Mode = 3 then
               Code := To_Unbounded_String ("invalid:wrong");
            end if;
         else
            --  Test the comparator with oracle inputs, never a library result.
            Value := Fixtures.Num (Fixtures.Field (Row, Fixtures.Column (Data, "o")));
            if Mode = 1 or else (Mode = 4 and Reverse_Order) then
               Value := Value + 1.0;
            elsif Mode = 2 then
               Value := Fixtures.Num ("nan");
            elsif Mode >= 5 then
               Value := Value + (if Mode = 5 then 0.5 else 4.0) *
                 Fixtures.Num (Fixtures.Field (Row, Fixtures.Column (Data, "k"))) *
                 (Eps * Fixtures.Num (Fixtures.Field (Row, Fixtures.Column (Data, "scale"))));
            end if;
         end if;
      end Evaluate;
   begin
      for Kind in 1 .. 4 loop
         Eps := (if Kind <= 2 then Long_Helpers.Epsilon
                 else Long_Float (Float_Helpers.Epsilon));
         for Attempt in 0 .. (if Kind mod 2 = 1 then 3 else 6) loop
            Mode := Attempt;
            Raised := False;
            begin
               Fixtures.Replay
                 (Data, Fixtures.Field (Data.Rows (1), Fixtures.Column (Data, "function")),
                  Eps, Evaluate'Access, Counts);
            exception
               when E : Fixtures.Fixture_Error =>
                  Raised := True;
                  Assert (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "failed rows:") > 0,
                    "replay failure must identify rows");
            end;
            Assert (Raised = (Attempt in 1 .. 4 | 6 and then not (Kind mod 2 = 0 and Attempt = 3)),
                    "replay must accept the oracle and reject changed results");
            Assert (Counts.Rows > 0, "no rows replayed");
            if Kind mod 2 = 1 then
               Assert (Counts.Error_Rows > 0, "no error rows replayed");
            end if;
         end loop;
         Data := Fixtures.Read
           ((case Kind is
                when 1 => "discrepancy.tsv", when 2 => "points_f32.tsv",
                when others => "discrepancy_f32.tsv"));
      end loop;
   end Test_Replay;

   procedure Test_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/fields.tsv");
      Ada.Text_IO.Put (File, "# comment" & ASCII.CR & ASCII.LF);
      Ada.Text_IO.Put (File, "a" & ASCII.HT & "b" & ASCII.HT & "c" & ASCII.CR & ASCII.LF);
      Ada.Text_IO.Put (File, ASCII.HT & "-" & ASCII.HT & ASCII.CR & ASCII.LF);
      Ada.Text_IO.Close (File);
      declare
         Data : constant Fixtures.Table := Fixtures.Read ("fields.tsv", "target/ada/");
         Row : constant String := Data.Rows (1);
      begin
         Assert (Fixtures.Column (Data, "c") = 3, "CRLF header");
         Assert (Fixtures.Field (Row, 1) = "" and then Fixtures.Field (Row, 3) = "",
                 "empty fields must be preserved");
         Assert (Fixtures.Field (Row, 2) = "-", "missing marker must be preserved");
      end;
   end Test_Fields;

   procedure Test_Rounding (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Interfaces.Unsigned_64;
      Center, Half : Interfaces.Unsigned_64;
      Exact : Float;
   begin
      --  Integer tie and carry cases from the Rust Float trait tests.
      for Power in 24 .. 63 loop
         Center := Interfaces.Shift_Left (1, Power);
         Half := Interfaces.Shift_Left (1, Power - 24);
         Exact := Float'Scaling (1.0, Power);
         Assert (Float_Helpers.From_U64 (Center + Half) = Exact, "integer tie");
         Assert (Float_Helpers.From_U64 (Center + Half + 1) =
           Float'Adjacent (Exact, Float'Last), "integer above tie");
      end loop;
      Assert (Float_Helpers.Times_Pow2_Neg (1.0, 149) = Float'Succ (0.0),
              "f32 smallest subnormal");
      Assert (Long_Helpers.Times_Pow2_Neg (1.0, 1074) = Long_Float'Succ (0.0),
              "f64 smallest subnormal");
      Assert (Long_Helpers.Is_Finite (-0.0), "negative zero is finite");
      Assert (Fixtures.Bit_Equal (Long_Helpers.Absolute (-0.0), 0.0), "absolute zero");
   end Test_Rounding;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Discrepancy_Tests.Test_Replay'Access,
         "Discrepancy fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Discrepancy_Tests.Test_Rules'Access,
         "Discrepancy errors and known values");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Periodic_Tests.Test_Replay'Access,
         "Periodic discrepancy fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Periodic_Tests.Test_Rules'Access,
         "Periodic discrepancy errors and known values");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Periodic_Tests.Test_Hash'Access, "Hash fixtures and Rust tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Lattice_Tests.Test_Replay'Access,
         "Lattice fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Lattice_Tests.Test_Rules'Access,
         "Lattice errors and Rust tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Radical_Tests.Test_Replay'Access,
         "Radical, Owen and Halton fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Radical_Tests.Test_Rules'Access,
         "Radical, Owen and Halton errors and Rust tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Permuted_Tests.Test_Replay'Access,
         "Permuted fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Permuted_Tests.Test_Rules'Access,
         "Permuted errors and Rust tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Owen_Sobol_Tests.Test_Replay'Access,
         "Owen Sobol fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Owen_Sobol_Tests.Test_Rules'Access,
         "Owen Sobol errors and Rust tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Doc_Tests.Test_Example'Access,
         "The example of docs/ada.md equals the program and its output");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Doc_Tests.Test_Every_Function'Access,
         "Every public Ada function is in docs/ada.md");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Sobol_Tests.Test_Replay'Access,
         "Sobol fixtures replay in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Sobol_Tests.Test_Rules'Access,
         "Sobol errors and Rust tests");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Unrestricted_Access, "Replay accepts and rejects O/X/P results");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Fields'Unrestricted_Access, "CRLF and empty fields");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Rounding'Unrestricted_Access, "Rounding and subnormals");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Row_Counts'Unrestricted_Access, "Row counts equal the header");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "Bad row names the line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Numbers'Unrestricted_Access, "Number fields and bounds");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Helpers'Unrestricted_Access, "Float helpers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Unrestricted_Access, "Constants for both float types");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Qmc");
   end Name;

   type Case_Access is access Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_Access'(new Test_Case));
      return Result;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
