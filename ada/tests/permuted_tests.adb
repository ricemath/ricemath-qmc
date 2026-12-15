with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;
with Ricemath_Qmc.Generic_Halton;
with Ricemath_Qmc.Generic_Permuted;
with Ricemath_Qmc.Hash;

package body Permuted_Tests with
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
      package P is new Ricemath_Qmc.Generic_Permuted (Real);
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
         N    : constant P.U64 := P.U64'Value (Col ("n"));
         Name : constant String := Col ("function");

         procedure Take (Pt : P.Point) is
         begin
            if Pt.OK then
               Value := H.To_F64 (Pt.Values (Natural'Value (Col ("j")) + 1));
            else
               Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
                 (Code (Pt.Err));
            end if;
         end Take;
      begin
         Code_Out := Ada.Strings.Unbounded.Null_Unbounded_String;
         Value := 0.0;
         if Name = "scrambled_radical_inverse" then
            declare
               S : constant P.Scalar :=
                 P.Scrambled_Radical_Inverse
                   (N, P.U32'Value (Col ("a")), P.U64'Value (Col ("b")));
            begin
               if S.OK then
                  Value := H.To_F64 (S.Value);
               else
                  Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
                    (Code (S.Err));
               end if;
            end;
         elsif Name = "scrambled_halton_point" then
            Take (P.Scrambled_Halton_Point
                    (N, P.U64'Value (Col ("b")), Natural'Value (Col ("dim"))));
         else
            Take (P.Leaped_Halton_Point
                    (N, P.U64'Value (Col ("a")), Natural'Value (Col ("dim"))));
         end if;
      end Evaluate;

      procedure Run (Name : String; Rows, Errors : Natural) is
      begin
         Fixtures.Replay (Data, Name, Eps, Evaluate'Access, Counts);
         Assert (Counts.Rows = Rows and then Counts.Error_Rows = Errors,
                 File_Name & " " & Name & ": row counts");
      end Run;
   begin
      Run ("scrambled_radical_inverse", 364, 4);
      Run ("scrambled_halton_point", 1282, 2);
      Run ("leaped_halton_point", 192, 3);
   end Replay_File;

   procedure Replay_F64 is new Replay_File (Long_Float);
   procedure Replay_F32 is new Replay_File (Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_F64 ("points.tsv", 2.0 ** (-52));
      Replay_F32 ("points_f32.tsv", Long_Float (Float'Epsilon));
   end Test_Replay;

   package P64 is new Ricemath_Qmc.Generic_Permuted (Long_Float);
   package T64 is new Ricemath_Qmc.Generic_Halton (Long_Float);
   use type P64.Real_Array;

   --  Port of the stratification test: the first Count values of a base fill
   --  every interval [k / Count, (k + 1) / Count) once.
   function Stratified (Base : P64.U32; Seed : P64.U64; Count : Positive)
      return Boolean
   is
      Seen : array (0 .. Count - 1) of Boolean := [others => False];
      Slot : Natural;
   begin
      for N in 0 .. Count - 1 loop
         Slot := Natural (Long_Float'Floor
           (P64.Scrambled_Radical_Inverse (P64.U64 (N), Base, Seed).Value
            * Long_Float (Count)));
         if Seen (Slot) then
            return False;
         end if;
         Seen (Slot) := True;
      end loop;
      return True;
   end Stratified;

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad_Base  : constant P64.Scalar := P64.Scrambled_Radical_Inverse (5, 4, 1);
      Bad_Perm  : constant P64.Scalar := P64.Permuted_Radical_Inverse (5, 257, 1);
      Perm_Err  : constant P64.Scalar := P64.Permuted_Radical_Inverse (5, 9, 1);
      Y         : constant P64.Scalar := P64.Scrambled_Radical_Inverse (5, 3, 1);
      Z         : constant P64.Scalar := P64.Scrambled_Radical_Inverse (5, 3, 2);
      Zero      : constant P64.Scalar := P64.Permuted_Radical_Inverse (0, 251, 1);
      Leap_Zero : constant P64.Point := P64.Leaped_Halton_Point (5, 0, 4);
      Leap_Out  : constant P64.Point := P64.Leaped_Halton_Point (5, 0, 0);
      Too_Big   : constant P64.Point :=
        P64.Leaped_Halton_Point (2**63, 409, 2);
      Wide      : constant P64.Point :=
        P64.Leaped_Halton_Point (2**32 - 1, 2**32 + 15, 3);
      Perm_Pt   : constant P64.Point := P64.Permuted_Halton_Point (7, 1, 54);
      Scr_Pt    : constant P64.Point := P64.Scrambled_Halton_Point (4, 9, 2);
      First     : constant P64.Scalar :=
        P64.Scrambled_Radical_Inverse
          (4, 2, Ricemath_Qmc.Hash.Dimension_Seed (9, 0));
   begin
      Assert (not Bad_Base.OK and then Code (Bad_Base.Err) = "invalid:base"
              and then Message (Bad_Base.Err)
                = "invalid input base: must be one of the first 1000 primes",
              "scrambled base error");
      Assert (not Bad_Perm.OK and then not Perm_Err.OK
              and then Message (Perm_Err.Err)
                = "invalid input base: must be one of the first 54 primes",
              "permuted base error");
      Assert (Y.OK and then Z.OK and then Y.Value /= Z.Value
              and then Y.Value in 0.0 .. 0.999_999_999,
              "two seeds give different values");
      Assert (Stratified (3, 99, 243) and then Stratified (5, 7, 3125),
              "the first power of the base is stratified");
      Assert (Zero.OK and then Zero.Value in 0.0 .. 0.999_999_999,
              "permuted result in [0, 1)");
      Assert (not Leap_Zero.OK and then Code (Leap_Zero.Err) = "invalid:leap"
              and then Message (Leap_Zero.Err)
                = "invalid input leap: must be at least 1",
              "a zero leap is an error");
      Assert (not Leap_Out.OK and then Code (Leap_Out.Err) = "invalid:out",
              "out is checked before leap");
      Assert (not Too_Big.OK and then Code (Too_Big.Err) = "invalid:n"
              and then Message (Too_Big.Err)
                = "invalid input n: n * leap is too large",
              "an index that is too large is an error");
      Assert (Wide.OK and then Wide.Values (1) in 0.0 .. 0.999_999_999,
              "a product above 64 bits is allowed");
      for N in P64.U64 (0) .. 5 loop
         for Leap in P64.U64 (1) .. 2 loop
            declare
               L : constant P64.Point :=
                 P64.Leaped_Halton_Point (N, Leap * 409, 5);
               H : constant T64.Point := T64.Halton_Point (N * Leap * 409, 5);
            begin
               Assert (L.OK and then H.OK and then L.Values = P64.Real_Array (H.Values),
                       "a leap is the Halton point of the product");
            end;
         end loop;
      end loop;
      Assert (Perm_Pt.OK and then Perm_Pt.Dim = 54
              and then (for all V of Perm_Pt.Values => V in 0.0 .. 0.999_999_999),
              "permuted point in [0, 1)");
      Assert (not P64.Permuted_Halton_Point (7, 1, 55).OK
              and then not P64.Permuted_Halton_Point (7, 1, 0).OK,
              "permuted point dimension errors");
      Assert (Scr_Pt.OK and then First.OK and then Scr_Pt.Values (1) = First.Value,
              "scrambled point uses the dimension seed");
   end Test_Rules;

end Permuted_Tests;
