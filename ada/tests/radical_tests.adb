with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;
with Ricemath_Qmc.Generic_Halton;
with Ricemath_Qmc.Generic_Owen;
with Ricemath_Qmc.Generic_Radical;

package body Radical_Tests with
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
      package R is new Ricemath_Qmc.Generic_Radical (Real);
      package O is new Ricemath_Qmc.Generic_Owen (Real);
      package T is new Ricemath_Qmc.Generic_Halton (Real);
      package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);
      Data   : constant Fixtures.Table := Fixtures.Read (File_Name);
      Counts : Fixtures.Report;

      procedure Evaluate
        (Row : String; Reverse_Order : Boolean; Value : out Long_Float;
         Code_Out : out Ada.Strings.Unbounded.Unbounded_String)
      is
         pragma Unreferenced (Reverse_Order);
         function Col (Name : String) return String
         is (Fixtures.Field (Row, Fixtures.Column (Data, Name)));
         N    : constant R.U64 := R.U64'Value (Col ("n"));
         Name : constant String := Col ("function");
      begin
         Code_Out := Ada.Strings.Unbounded.Null_Unbounded_String;
         Value := 0.0;
         if Name = "radical_inverse" then
            declare
               S : constant R.Scalar :=
                 R.Radical_Inverse (N, R.U32'Value (Col ("a")));
            begin
               if S.OK then
                  Value := H.To_F64 (S.Value);
               else
                  Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
                    (Code (S.Err));
               end if;
            end;
         elsif Name = "van_der_corput" then
            Value := H.To_F64 (R.Van_Der_Corput (N));
         elsif Name = "unit_from_u64" then
            Value := H.To_F64 (R.Unit_From_U64 (N));
         elsif Name = "owen_van_der_corput" then
            Value := H.To_F64 (O.Owen_Van_Der_Corput (N, R.U64'Value (Col ("b"))));
         else
            declare
               Dim : constant Natural := Natural'Value (Col ("dim"));
               P   : constant T.Point :=
                 (if Name = "hammersley_point"
                  then T.Hammersley_Point (N, T.U64'Value (Col ("a")), Dim)
                  elsif Name = "halton_points"
                  then T.Halton_Points (N, Dim, Natural'Value (Col ("a")))
                  else T.Halton_Point (N, Dim));
            begin
               if P.OK then
                  Value := H.To_F64 (P.Values (Natural'Value (Col ("j")) + 1));
               else
                  Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
                    (Code (P.Err));
               end if;
            end;
         end if;
      end Evaluate;
   begin
      declare
         procedure Run (Name : String) is
         begin
            Fixtures.Replay (Data, Name, Eps, Evaluate'Access, Counts);
            Assert (Counts.Rows > 10, File_Name & " " & Name & ": rows");
            if Name = "radical_inverse" or else Name = "halton_point"
              or else Name = "hammersley_point" or else Name = "halton_points"
            then
               Assert (Counts.Error_Rows > 0, Name & ": error rows");
            end if;
         end Run;
      begin
         Run ("radical_inverse");
         Run ("van_der_corput");
         Run ("unit_from_u64");
         Run ("owen_van_der_corput");
         Run ("halton_point");
         Run ("hammersley_point");
         Run ("halton_points");
      end;
   end Replay_File;

   procedure Replay_F64 is new Replay_File (Long_Float);
   procedure Replay_F32 is new Replay_File (Float);

   package R64 is new Ricemath_Qmc.Generic_Radical (Long_Float);
   package O64 is new Ricemath_Qmc.Generic_Owen (Long_Float);
   package T64 is new Ricemath_Qmc.Generic_Halton (Long_Float);
   use type R64.U128;

   function Image (V : R64.U128) return String is
      Rest   : R64.U128 := V;
      Result : String (1 .. 40);
      Pos    : Natural := Result'Last;
   begin
      loop
         Result (Pos) := Character'Val (48 + Natural (Rest mod 10));
         Rest := Rest / 10;
         exit when Rest = 0;
         Pos := Pos - 1;
      end loop;
      return Result (Pos .. Result'Last);
   end Image;

   procedure Replay_Integers is
      Data : constant Fixtures.Table := Fixtures.Read ("integers.tsv");
      Rows, Errors : Natural := 0;

      function Col (Row, Name : String) return String
      is (Fixtures.Field (Row, Fixtures.Column (Data, Name)));
   begin
      for Row of Data.Rows loop
         declare
            Name : constant String := Fixtures.Field (Row, 1);
            N    : constant R64.U64 :=
              (if Col (Row, "n") = "-" then 0 else R64.U64'Value (Col (Row, "n")));
         begin
            if Name = "radical_inverse_exact" then
               declare
                  F : constant R64.Fraction :=
                    R64.Radical_Inverse_Exact (N, R64.U32'Value (Col (Row, "a")));
               begin
                  Rows := Rows + 1;
                  if Col (Row, "error") /= "-" then
                     Errors := Errors + 1;
                     Assert (not F.OK and then Code (F.Err) = Col (Row, "error"),
                             "radical exact error row");
                  else
                     Assert (F.OK and then
                       Image (if Col (Row, "j") = "0" then F.Num else F.Den)
                       = Col (Row, "o"), "radical exact row");
                  end if;
               end;
            elsif Name = "owen_scramble_u64" then
               Rows := Rows + 1;
               Assert (O64.Owen_Scramble_U64 (N, R64.U64'Value (Col (Row, "b")))
                       = R64.U64'Value (Col (Row, "o")), "owen scramble row");
            elsif Name = "nth_prime" then
               declare
                  P : constant T64.Prime := T64.Nth_Prime (Natural (N));
               begin
                  Rows := Rows + 1;
                  if Col (Row, "error") /= "-" then
                     Errors := Errors + 1;
                     Assert (not P.OK and then Code (P.Err) = Col (Row, "error"),
                             "nth_prime error row");
                  else
                     Assert (P.OK and then P.Value = Positive'Value (Col (Row, "o")),
                             "nth_prime row");
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Rows > 100 and then Errors > 0, "integer rows and error rows");
   end Replay_Integers;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_F64 ("points.tsv", 2.0 ** (-52));
      Replay_F32 ("points_f32.tsv", Long_Float (Float'Epsilon));
      Replay_Integers;
   end Test_Replay;

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R32 is new Ricemath_Qmc.Generic_Radical (Float);
      package O32 is new Ricemath_Qmc.Generic_Owen (Float);
      E : constant R64.Fraction := R64.Radical_Inverse_Exact (6, 2);
      Z : constant R64.Fraction := R64.Radical_Inverse_Exact (0, 3);
      B : constant R64.Fraction := R64.Radical_Inverse_Exact (5, 1);
      S : constant R64.Scalar := R64.Radical_Inverse (6, 2);
      P : constant T64.Point := T64.Halton_Point (1, 2);
      Bad : constant T64.Point := T64.Halton_Point (1, 1001);
      Max : constant R32.U64 := R32.U64'Last;
      Seen : array (0 .. 255) of Boolean := [others => False];
   begin
      Assert (E.OK and then E.Num = 3 and then E.Den = 8, "6 in base 2 is 3/8");
      Assert (Z.OK and then Z.Num = 0 and then Z.Den = 1, "index 0 is (0, 1)");
      Assert (not B.OK and then Message (B.Err) = "invalid input base: must be at least 2",
              "base error text");
      Assert (S.OK and then S.Value = 0.375, "radical inverse of 6 in base 2");
      Assert (R64.Van_Der_Corput (1) = 0.5 and then R64.Van_Der_Corput (3) = 0.75,
              "van der Corput values");
      Assert (R32.Van_Der_Corput (Max) < 1.0 and then R64.Unit_From_U64 (2**63) = 0.5,
              "unit conversions stay below 1");
      Assert (R32.Radical_Inverse (2, 3).Value < 2.0 / 3.0, "f32 truncates");
      Assert (O32.Owen_Van_Der_Corput (Max, 77) in 0.0 .. 0.999_999_9,
              "owen result in [0, 1)");
      Assert (P.OK and then P.Values (1) = 0.5 and then P.Values (2) = 1.0 / 3.0,
              "halton point 1");
      Assert (not Bad.OK and then Code (Bad.Err) = "invalid:out", "out error");
      Assert (not T64.Halton_Point (1, 0).OK, "dimension 0 is an error");
      declare
         Ham : constant T64.Point := T64.Hammersley_Point (1, 4, 2);
         Blk : constant T64.Point := T64.Halton_Points (0, 2, 4);
         Max_Start : constant T64.Point := T64.Halton_Points (R32.U64'Last, 1, 2);
      begin
         Assert (Ham.OK and then Ham.Values (1) = 0.25 and then Ham.Values (2) = 0.5,
                 "hammersley point 1 of 4");
         Assert (Code (T64.Hammersley_Point (4, 4, 2).Err) = "invalid:i",
                 "hammersley i error");
         Assert (Blk.OK and then Blk.Values (3) = 0.5 and then Blk.Values (4) = 1.0 / 3.0,
                 "halton points row 1");
         Assert (Code (Max_Start.Err) = "invalid:start", "halton points start error");
         Assert (T64.Halton_Points (5, 3, 0).OK, "empty block is allowed");
      end;
      Assert (T64.Nth_Prime (3).Value = 7 and then T64.Nth_Prime (999).Value = 7919,
              "primes");
      Assert (not T64.Nth_Prime (1000).OK
              and then Message (T64.Nth_Prime (1000).Err)
                       = "invalid input j: must be below MAX_DIMENSION",
              "nth_prime error text");
      Assert (O64.Owen_Scramble_U64 (0, 5) /= O64.Owen_Scramble_U64 (1, 5),
              "distinct inputs stay distinct");
      for X in 0 .. 255 loop
         Seen (Natural (Interfaces.Shift_Right
           (O64.Owen_Scramble_U64 (Interfaces.Shift_Left (R64.U64 (X), 56), 9), 56))) := True;
      end loop;
      Assert (Seen = [0 .. 255 => True], "scrambling permutes the leading byte");
   end Test_Rules;

end Radical_Tests;
