with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;
with Ricemath_Qmc.Generic_Lattice;

package body Lattice_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   use AUnit.Assertions;
   use Ricemath_Qmc;
   use type Interfaces.Unsigned_64;

   function Code (E : Error) return String
   is ((if E.Kind = Invalid_Input then "invalid:" else "length:") & E.Name);

   generic
      type Real is digits <>;
   procedure Replay_File (File_Name : String; Eps : Long_Float);

   procedure Replay_File (File_Name : String; Eps : Long_Float) is
      package G is new Ricemath_Qmc.Generic_Lattice (Real);
      package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);
      Data   : constant Fixtures.Table := Fixtures.Read (File_Name);
      Cases  : constant Fixtures.Table := Fixtures.Read ("cases.tsv");
      Counts : Fixtures.Report;

      function Case_Field (Name, Column : String) return String is
      begin
         for Row of Cases.Rows loop
            if Fixtures.Field (Row, 1) = Name then
               return Fixtures.Field (Row, Fixtures.Column (Cases, Column));
            end if;
         end loop;
         return "-";
      end Case_Field;

      function Generator_Of (Text : String) return G.U64_Array is
         Result : G.U64_Array (1 .. 16);
         Count  : Natural := 0;
         Start  : Positive := Text'First;
      begin
         for Pos in Text'First .. Text'Last + 1 loop
            if Pos > Text'Last or else Text (Pos) = ',' then
               Count := Count + 1;
               Result (Count) := G.U64'Value (Text (Start .. Pos - 1));
               Start := Pos + 1;
            end if;
         end loop;
         return Result (1 .. Count);
      end Generator_Of;

      function Shift_Of (Name : String; Dim : Natural) return G.Real_Array is
         Text   : constant String := Case_Field (Name, "shift");
         Result : G.Real_Array (1 .. 16);
         Count  : Natural := 0;
         Start  : Positive := Text'First;
      begin
         if Name = "bad_one" then
            return [1.0, 0.5];
         elsif Name = "bad_neg" then
            return [-0.25, 0.5];
         elsif Name = "bad_nan" then
            return [0.5, H.From_F64 (Fixtures.Num ("nan"))];
         elsif Text = "-" then
            return [1 .. Dim => 0.0];
         end if;
         for Pos in Text'First .. Text'Last + 1 loop
            if Pos > Text'Last or else Text (Pos) = ',' then
               Count := Count + 1;
               Result (Count) :=
                 H.From_F64 (Fixtures.Num (Text (Start .. Pos - 1)));
               Start := Pos + 1;
            end if;
         end loop;
         return Result (1 .. Count);
      end Shift_Of;

      procedure Evaluate
        (Row : String; Reverse_Order : Boolean; Value : out Long_Float;
         Code_Out : out Ada.Strings.Unbounded.Unbounded_String)
      is
         pragma Unreferenced (Reverse_Order);
         function Col (Name : String) return String
         is (Fixtures.Field (Row, Fixtures.Column (Data, Name)));
         Name  : constant String := Col ("case");
         Dim   : constant Natural := Natural'Value (Col ("dim"));
         Gen   : constant G.U64_Array :=
           Generator_Of
             (if Case_Field (Name, "generator") = "-" then "1,55"
              else Case_Field (Name, "generator"));
         Shifted : constant Boolean :=
           Fixtures.Field (Row, 1) = "shifted_lattice_point";
         P : constant G.Point :=
           (if Shifted
            then G.Shifted_Lattice_Point
                   (G.U64'Value (Col ("n")), G.U64'Value (Col ("a")), Gen,
                    Shift_Of (Name, Dim), Dim)
            else G.Lattice_Point
                   (G.U64'Value (Col ("n")), G.U64'Value (Col ("a")), Gen,
                    Dim));
      begin
         Code_Out := Ada.Strings.Unbounded.Null_Unbounded_String;
         Value := 0.0;
         if P.OK then
            Value := H.To_F64 (P.Values (Natural'Value (Col ("j")) + 1));
         else
            Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
              (Code (P.Err));
         end if;
      end Evaluate;
   begin
      for Shifted in Boolean loop
         declare
            Name : constant String :=
              (if Shifted then "shifted_lattice_point" else "lattice_point");
         begin
            Fixtures.Replay (Data, Name, Eps, Evaluate'Access, Counts);
            Assert (Counts.Rows > 100 and then Counts.Error_Rows > 0,
                    File_Name & " " & Name & ": value and error rows");
         end;
      end loop;
   end Replay_File;

   procedure Replay_F64 is new Replay_File (Long_Float);
   procedure Replay_F32 is new Replay_File (Float);

   procedure Replay_Korobov is
      Data   : constant Fixtures.Table := Fixtures.Read ("integers.tsv");
      Counts : Fixtures.Report;
      package G is new Ricemath_Qmc.Generic_Lattice (Long_Float);

      procedure Evaluate
        (Row : String; Reverse_Order : Boolean; Value : out Long_Float;
         Code_Out : out Ada.Strings.Unbounded.Unbounded_String)
      is
         pragma Unreferenced (Reverse_Order);
         function Col (Name : String) return String
         is (Fixtures.Field (Row, Fixtures.Column (Data, Name)));
         Dim : constant Natural := Natural'Value (Col ("dim"));
         R   : constant G.Integers :=
           G.Korobov_Generator
             (G.U64'Value (Col ("a")), G.U64'Value (Col ("b")), Dim);
      begin
         Code_Out := Ada.Strings.Unbounded.Null_Unbounded_String;
         Value := 0.0;
         if R.OK then
            --  The fixture value is checked as a number, bit for bit
            --  (every entry of these rows is below 2**63).
            Value :=
              Long_Float (R.Values (Natural'Value (Col ("j")) + 1));
            Assert (Long_Float (G.U64'Value (Col ("o"))) = Value
                    and then R.Values (Natural'Value (Col ("j")) + 1)
                             = G.U64'Value (Col ("o")),
                    "korobov entry equals the fixture integer");
         else
            Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
              (Code (R.Err));
         end if;
      end Evaluate;
   begin
      Fixtures.Replay (Data, "korobov_generator", 0.0, Evaluate'Access, Counts);
      Assert (Counts.Rows > 10 and then Counts.Error_Rows > 0,
              "korobov rows and error rows");
   end Replay_Korobov;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_F64 ("points.tsv", 2.0 ** (-52));
      Replay_F32 ("points_f32.tsv", 2.0 ** (-23));
      Replay_Korobov;
   end Test_Replay;

   generic
      type Real is digits <>;
   procedure Rules (Label : String);

   procedure Rules (Label : String) is
      package G is new Ricemath_Qmc.Generic_Lattice (Real);
      Fib : constant G.U64_Array := [1, 55];
      NaN : constant Real := Real (Fixtures.Num ("nan"));

      function Fails (P : G.Point; Name : String) return Boolean
      is (not P.OK and then P.Err.Name = Name);
   begin
      --  Errors name the Rust inputs, in the Rust order.
      Assert (Fails (G.Lattice_Point (3, 0, [1], 1), "n_points"),
              Label & " n_points");
      Assert (Fails (G.Lattice_Point (3, 5, [1 .. 0 => 0], 0), "out"),
              Label & " out");
      declare
         P : constant G.Point := G.Lattice_Point (3, 5, [1], 2);
      begin
         Assert (Fails (P, "generator") and then P.Err.Kind = Length_Mismatch
                 and then P.Err.Expected = 2 and then P.Err.Got = 1,
                 Label & " generator length");
         Assert (Message (P.Err) = "length of generator is 1, it must be 2",
                 Label & " text");
      end;
      Assert (Fails (G.Shifted_Lattice_Point (1, 89, Fib, [0.5], 2), "shift"),
              Label & " short shift");
      for S of G.Real_Array'[1.0, -0.25, NaN] loop
         Assert (Fails (G.Shifted_Lattice_Point (1, 89, Fib, [S, 0.5], 2),
                        "shift"), Label & " bad shift");
      end loop;
      Assert (G.Korobov_Generator (5, 0, 2).OK = False, Label & " korobov");
      Assert (G.Korobov_Generator (5, 1, 0).OK, Label & " empty korobov");
      --  Korobov steps multiply modulo N.
      declare
         K : constant G.Integers := G.Korobov_Generator (76, 1021, 8);
      begin
         Assert (K.Values (1) = 1 and then K.Values (3) = 671, "powers");
         for J in 1 .. 7 loop
            Assert (K.Values (J + 1) = K.Values (J) * 76 mod 1021, "step");
         end loop;
         --  A zero shift (and -0.0) matches the plain rule; period N.
         for N of G.U64_Array'[0, 1, 500, G.U64'Last] loop
            declare
               Plain : constant G.Point := G.Lattice_Point (N, 1021, K.Values, 8);
               Zero  : constant G.Point :=
                 G.Shifted_Lattice_Point (N, 1021, K.Values, [1 .. 8 => -0.0], 8);
            begin
               Assert (Plain.OK and then Zero.OK
                       and then Plain.Values = Zero.Values, Label & " zero shift");
            end;
         end loop;
      end;
      for N in G.U64'(0) .. 88 loop
         Assert (G.Lattice_Point (N, 89, Fib, 2).Values
                 = G.Lattice_Point (N + 89, 89, Fib, 2).Values, "period");
      end loop;
      --  A shift of 2**-p truncates to zero below 2**-64.
      for P in 1 .. Real'Machine_Mantissa - Real'Machine_Emin loop
         declare
            S : constant Real := Real'Scaling (1.0, -P);
            R : constant G.Point :=
              G.Shifted_Lattice_Point (0, 1, [0], [S], 1);
         begin
            Assert (R.OK and then R.Values (1) = (if P <= 64 then S else 0.0),
                    Label & " power of two shift");
         end;
      end loop;
   end Rules;

   procedure Rules_F64 is new Rules (Long_Float);
   procedure Rules_F32 is new Rules (Float);

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Rules_F64 ("f64");
      Rules_F32 ("f32");
   end Test_Rules;

end Lattice_Tests;
