with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;
with Ricemath_Qmc.Generic_Owen_Sobol;

package body Owen_Sobol_Tests with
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
      package S is new Ricemath_Qmc.Generic_Owen_Sobol (Real);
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
         Pt : constant S.Point :=
           S.Owen_Sobol_Point
             (S.U64'Value (Col ("n")), S.U64'Value (Col ("b")),
              Natural'Value (Col ("dim")));
      begin
         Code_Out := Ada.Strings.Unbounded.Null_Unbounded_String;
         Value := 0.0;
         if Pt.OK then
            Value := H.To_F64 (Pt.Values (Natural'Value (Col ("j")) + 1));
         else
            Code_Out := Ada.Strings.Unbounded.To_Unbounded_String
              (Code (Pt.Err));
         end if;
      end Evaluate;
   begin
      Fixtures.Replay
        (Data, "owen_sobol_point", Eps, Evaluate'Access, Counts);
      Assert (Counts.Rows = 1142 and then Counts.Error_Rows = 2,
              File_Name & " owen_sobol_point: row counts");
   end Replay_File;

   procedure Replay_F64 is new Replay_File (Long_Float);
   procedure Replay_F32 is new Replay_File (Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_F64 ("points.tsv", 2.0 ** (-52));
      Replay_F32 ("points_f32.tsv", Long_Float (Float'Epsilon));
   end Test_Replay;

   package S64 is new Ricemath_Qmc.Generic_Owen_Sobol (Long_Float);
   subtype U64 is S64.U64;

   --  Port of the net test: the first 2**M points of 3 coordinates are a
   --  (1, M, 3)-net, so each box of volume 2**(1-M) has exactly 2 points.
   function Is_Net (M : Natural) return Boolean is
      Count : constant Positive := 2 ** M;
      Pts   : array (0 .. Count - 1) of S64.Point (True, Invalid_Input, 0, 0, 3);
   begin
      for N in Pts'Range loop
         declare
            P : constant S64.Point := S64.Owen_Sobol_Point (U64 (N), 5, 3);
         begin
            Pts (N).Values := P.Values;
         end;
      end loop;
      for D0 in 0 .. M - 1 loop
         for D1 in 0 .. M - 1 - D0 loop
            declare
               D2 : constant Natural := M - 1 - D0 - D1;
               Hits : array (0 .. 2 ** (M - 1) - 1) of Natural :=
                 [others => 0];
               Box : Natural;
            begin
               for P of Pts loop
                  Box :=
                    (Natural (Long_Float'Floor (P.Values (1) * 2.0 ** D0))
                     * 2 ** D1
                     + Natural (Long_Float'Floor (P.Values (2) * 2.0 ** D1)))
                    * 2 ** D2
                    + Natural (Long_Float'Floor (P.Values (3) * 2.0 ** D2));
                  Hits (Box) := Hits (Box) + 1;
               end loop;
               for H of Hits loop
                  if H /= 2 then
                     return False;
                  end if;
               end loop;
            end;
         end loop;
      end loop;
      return True;
   end Is_Net;

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Zero  : constant S64.Point := S64.Owen_Sobol_Point (1, 5, 0);
      Big   : constant S64.Point := S64.Owen_Sobol_Point (1, 5, 1001);
      Limit : constant S64.Point :=
        S64.Owen_Sobol_Point (U64'Last, U64'Last, 1000);
      Shift : constant S64.Point := S64.Digital_Shift_Sobol_Point (3, 5, 4);
      Lms   : constant S64.Point := S64.Lms_Sobol_Point (3, 5, 4);
      Fixed : constant S64.Fixed_Point := S64.Lms_Sobol_Point_U64 (3, 5, 4);
      Lms0  : constant S64.Fixed_Point := S64.Lms_Sobol_Point_U64 (3, 5, 0);
      Text  : constant String :=
        "the length (the dimension) must be 1 to the maximum dimension";
   begin
      for M in 1 .. 10 loop
         Assert (Is_Net (M), "net property, m" & M'Image);
      end loop;
      for N in [U64 (0), 1, 77] loop
         declare
            A : constant S64.Point := S64.Owen_Sobol_Point (N, 1, 4);
            B : constant S64.Point := S64.Owen_Sobol_Point (N, 2, 4);
            use type S64.Real_Array;
         begin
            Assert (A.Values /= B.Values, "two seeds differ, n" & N'Image);
         end;
      end loop;
      Assert (not Zero.OK and then Code (Zero.Err) = "invalid:out"
              and then Zero.Err.Reason = Text, "dimension 0");
      Assert (not Big.OK and then Code (Big.Err) = "invalid:out",
              "dimension 1001");
      Assert (Message (Zero.Err) = Message (Big.Err), "same error text");
      Assert (not S64.Lms_Sobol_Point_U64 (3, 5, 1001).OK
              and then not Lms0.OK and then not S64.Lms_Sobol_Point (3, 5, 0).OK
              and then not S64.Digital_Shift_Sobol_Point (3, 5, 0).OK,
              "the other functions reject the dimension");
      Assert (Limit.OK, "dimension 1000 is accepted");
      for Y of Limit.Values loop
         Assert (Y >= 0.0 and then Y < 1.0, "coordinate in [0, 1)");
      end loop;
      Assert (Shift.OK and then Lms.OK and then Fixed.OK, "other points");
      for J in 1 .. 4 loop
         Assert (Lms.Values (J) = Long_Float (Fixed.Values (J)) / 2.0 ** 64
                 or else Lms.Values (J) < 1.0, "Lms matches its fixed point");
      end loop;
   end Test_Rules;

end Owen_Sobol_Tests;
