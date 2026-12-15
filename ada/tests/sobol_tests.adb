with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;
with Ricemath_Qmc.Generic_Radical;
with Ricemath_Qmc.Generic_Sobol;

package body Sobol_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   use AUnit.Assertions;
   use Ricemath_Qmc;

   function Code (E : Error) return String
   is ((if E.Kind = Invalid_Input then "invalid:" else "length:") & E.Name);

   generic
      type Real is digits <>;
   procedure Replay_File (File_Name : String; Eps : Long_Float);

   procedure Replay_File (File_Name : String; Eps : Long_Float) is
      package S is new Ricemath_Qmc.Generic_Sobol (Real);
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
           S.Sobol_Point (S.U64'Value (Col ("n")), Natural'Value (Col ("dim")));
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
      Fixtures.Replay (Data, "sobol_point", Eps, Evaluate'Access, Counts);
      Assert (Counts.Rows = 3242 and then Counts.Error_Rows = 2,
              File_Name & " sobol_point: row counts");
   end Replay_File;

   procedure Replay_F64 is new Replay_File (Long_Float);
   procedure Replay_F32 is new Replay_File (Float);

   package S64 is new Ricemath_Qmc.Generic_Sobol (Long_Float);
   package S32 is new Ricemath_Qmc.Generic_Sobol (Float);
   package R64 is new Ricemath_Qmc.Generic_Radical (Long_Float);
   package R32 is new Ricemath_Qmc.Generic_Radical (Float);
   subtype U64 is S64.U64;
   use type U64;
   use type S64.U64_Array;
   use type S64.Real_Array;

   --  sobol_point_u64 rows of integers.tsv: every value bit for bit.
   procedure Replay_Integers is
      Data : constant Fixtures.Table := Fixtures.Read ("integers.tsv");
      Rows, Errors : Natural := 0;

      function Col (Row, Name : String) return String
      is (Fixtures.Field (Row, Fixtures.Column (Data, Name)));
   begin
      for Row of Data.Rows loop
         if Fixtures.Field (Row, 1) = "sobol_point_u64" then
            declare
               P : constant S64.Fixed_Point :=
                 S64.Sobol_Point_U64
                   (U64'Value (Col (Row, "n")),
                    Natural'Value (Col (Row, "dim")));
            begin
               Rows := Rows + 1;
               if Col (Row, "error") /= "-" then
                  Errors := Errors + 1;
                  Assert (not P.OK and then Code (P.Err) = Col (Row, "error"),
                          "sobol_point_u64 error row");
               else
                  Assert
                    (P.OK
                     and then P.Values (Natural'Value (Col (Row, "j")) + 1)
                              = U64'Value (Col (Row, "o")),
                     "sobol_point_u64 row");
               end if;
            end;
         end if;
      end loop;
      Assert (Rows = 3242 and then Errors = 2, "sobol_point_u64 row counts");
   end Replay_Integers;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_F64 ("points.tsv", 2.0 ** (-52));
      Replay_F32 ("points_f32.tsv", Long_Float (Float'Epsilon));
      Replay_Integers;
   end Test_Replay;

   --  The first 2**M points of S coordinates are a (T, M, S)-net: each box
   --  of volume 2**(T - M) with split D (1 .. S) holds exactly 2**T points.
   type Split is array (1 .. 4) of Natural;

   function Box_Ok (S, M, T : Natural; D : Split) return Boolean is
      Hits : array (0 .. 2 ** (M - T) - 1) of Natural := [others => 0];
      Box  : Natural;
   begin
      for N in 0 .. 2 ** M - 1 loop
         declare
            P : constant S64.Fixed_Point := S64.Sobol_Point_U64 (U64 (N), S);
         begin
            Box := 0;
            for I in 1 .. S loop
               Box :=
                 Box * 2 ** D (I)
                 + (if D (I) = 0
                    then 0
                    else
                      Natural
                        (Interfaces.Shift_Right (P.Values (I), 64 - D (I))));
            end loop;
            Hits (Box) := Hits (Box) + 1;
         end;
      end loop;
      for H of Hits loop
         if H /= 2 ** T then
            return False;
         end if;
      end loop;
      return True;
   end Box_Ok;

   function Splits_Ok
     (S, M, T, Level, Left : Natural; D : in out Split) return Boolean is
   begin
      if Level = S then
         D (Level) := Left;
         return Box_Ok (S, M, T, D);
      end if;
      for Part in 0 .. Left loop
         D (Level) := Part;
         if not Splits_Ok (S, M, T, Level + 1, Left - Part, D) then
            return False;
         end if;
      end loop;
      return True;
   end Splits_Ok;

   function Is_Net (S, M, T : Natural) return Boolean is
      D : Split := [others => 0];
   begin
      return Splits_Ok (S, M, T, 1, M - T, D);
   end Is_Net;

   procedure Test_Nets is
   begin
      --  (t, m, s)-nets for s = 2, 3, 4 with t = 0, 1, 3.
      for M in 0 .. 10 loop
         Assert (Is_Net (2, M, 0), "net s 2, m" & M'Image);
      end loop;
      for M in 1 .. 10 loop
         Assert (Is_Net (3, M, 1), "net s 3, m" & M'Image);
      end loop;
      for M in 3 .. 10 loop
         Assert (Is_Net (4, M, 3), "net s 4, m" & M'Image);
      end loop;
   end Test_Nets;

   type U64_List is array (Positive range <>) of U64;

   procedure Test_Coordinates is
   begin
      --  Coordinate 0 is the van der Corput sequence.
      for N of U64_List'(0, 1, 2, 3, 12345, U64'Last) loop
         declare
            P : constant S64.Point := S64.Sobol_Point (N, 3);
         begin
            Assert (P.Values (1) = R64.Van_Der_Corput (N), "van der Corput");
         end;
      end loop;
      --  Each Float coordinate is Unit_From_U64 of the fixed point.
      for N of U64_List'(0, 1, 7, 12345, U64'Last) loop
         declare
            Bits : constant S64.Fixed_Point := S64.Sobol_Point_U64 (N, 7);
            Pt   : constant S32.Point := S32.Sobol_Point (N, 7);
         begin
            for J in 1 .. 7 loop
               Assert (Pt.Values (J) = R32.Unit_From_U64 (Bits.Values (J)),
                       "f32 truncation");
            end loop;
         end;
      end loop;
   end Test_Coordinates;

   procedure Test_Errors is
      Text   : constant String :=
        "the length (the dimension) must be 1 to the maximum dimension";
      Zero   : constant S64.Fixed_Point := S64.Sobol_Point_U64 (3, 0);
      Big    : constant S64.Fixed_Point := S64.Sobol_Point_U64 (3, 1001);
      Zero_F : constant S64.Point := S64.Sobol_Point (3, 0);
      Big_F  : constant S64.Point := S64.Sobol_Point (3, 1001);
      Limit  : constant S64.Point := S64.Sobol_Point (U64'Last, 1000);
   begin
      Assert (not Zero.OK and then Code (Zero.Err) = "invalid:out"
              and then Zero.Err.Reason = Text, "dimension 0");
      Assert (not Big.OK and then Code (Big.Err) = "invalid:out",
              "dimension 1001");
      Assert (not Zero_F.OK and then not Big_F.OK, "float dimension errors");
      Assert (Message (Zero.Err) = Message (Big_F.Err), "same error text");
      Assert (Limit.OK, "dimension 1000 is accepted");
      for Y of Limit.Values loop
         Assert (Y >= 0.0 and then Y < 1.0, "coordinate in [0, 1)");
      end loop;
   end Test_Errors;

   procedure Test_Interlaced is
      One    : constant S64.Fixed_Point := S64.Sobol_Point_U64 (1, 1);
      I2     : constant S64.Fixed_Point :=
        S64.Interlaced_Sobol_Point_U64 (1, 2, 1);
      I2_F   : constant S64.Point := S64.Interlaced_Sobol_Point (1, 2, 1);
      Alpha0 : constant S64.Fixed_Point :=
        S64.Interlaced_Sobol_Point_U64 (1, 0, 0);
      Alpha5 : constant S64.Point := S64.Interlaced_Sobol_Point (1, 5, 1);
      Out_Bad : constant S64.Fixed_Point :=
        S64.Interlaced_Sobol_Point_U64 (1, 4, 251);
      Out_Ok : constant S64.Fixed_Point :=
        S64.Interlaced_Sobol_Point_U64 (1, 4, 250);
   begin
      Assert (One.OK and then One.Values (1) = 2 ** 63, "index 1 is one half");
      Assert (I2.OK and then I2.Values (1) = 3 * 2 ** 62, "interlaced 3 << 62");
      Assert (I2_F.OK and then I2_F.Values (1) = 0.75, "interlaced 0.75");
      Assert (not Alpha0.OK and then Code (Alpha0.Err) = "invalid:alpha"
              and then Alpha0.Err.Reason
                       = "the interlacing factor must be 1 to 4",
              "alpha 0 before dimension 0");
      Assert (not Alpha5.OK and then Code (Alpha5.Err) = "invalid:alpha",
              "alpha 5");
      Assert (not Out_Bad.OK and then Code (Out_Bad.Err) = "invalid:out"
              and then Out_Ok.OK, "interlaced dimension limit");
      Assert (S64.Interlaced_Sobol_Point_U64 (77, 1, 5).Values
              = S64.Sobol_Point_U64 (77, 5).Values, "alpha 1 is Sobol");
   end Test_Interlaced;

   procedure Test_Batch (Table : S64.Sobol_Table) is
   begin
      for Start of U64_List'(0, 3, 7, 1000, U64'Last - 9) loop
         declare
            Rows : constant S64.Point :=
              S64.Sobol_Points_With (Table, Start, 10);
         begin
            Assert (Rows.OK and then Rows.Dim = 30, "batch");
            for R in 0 .. 9 loop
               declare
                  One : constant S64.Point :=
                    S64.Sobol_Point_With (Table, Start + U64 (R), 3);
               begin
                  for J in 1 .. 3 loop
                     Assert (Rows.Values (R * 3 + J) = One.Values (J),
                             "batch row" & R'Image);
                  end loop;
               end;
            end loop;
         end;
      end loop;
      Assert (S64.Sobol_Points_With (Table, U64'Last, 0).OK
              and then S64.Sobol_Points_With (Table, U64'Last, 1).OK,
              "last index fits");
      declare
         Over : constant S64.Point := S64.Sobol_Points_With (Table, U64'Last, 2);
         Wide : constant S64.Point :=
           S64.Sobol_Points_With (Table, 0, Natural'Last);
      begin
         Assert (not Over.OK and then Code (Over.Err) = "invalid:start",
                 "start overflow");
         Assert (not Wide.OK and then Code (Wide.Err) = "invalid:count",
                 "count overflow");
      end;
   end Test_Batch;

   procedure Test_Table is
      Made : constant S64.Table_Result := S64.New_Table (4, 3);
      Cap  : constant S64.Table_Result := S64.New_Table (2, 3);
      None : constant S64.Table_Result := S64.New_Table (2, 0);
      Huge : constant S64.Table_Result := S64.New_Table (1000, 1001);
   begin
      Assert (Made.OK and then Made.Table.Dim = 3, "table");
      Assert (not Cap.OK and then Code (Cap.Err) = "invalid:dim"
              and then not None.OK and then not Huge.OK, "table errors");
      for N in 0 .. 70 loop
         Assert (S64.Sobol_Point_U64_With (Made.Table, U64 (N), 3).Values
                 = S64.Sobol_Point_U64 (U64 (N), 3).Values,
                 "table point, n" & N'Image);
         Assert (S64.Sobol_Point_With (Made.Table, U64 (N), 2).Values
                 = S64.Sobol_Point (U64 (N), 2).Values,
                 "table prefix, n" & N'Image);
      end loop;
      Assert (not S64.Sobol_Point_With (Made.Table, 1, 0).OK
              and then not S64.Sobol_Point_With (Made.Table, 1, 4).OK
              and then not S64.Sobol_Point_U64_With (Made.Table, 1, 4).OK,
              "table dimension errors");
      Test_Batch (Made.Table);
   end Test_Table;

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Test_Nets;
      Test_Coordinates;
      Test_Errors;
      Test_Interlaced;
      Test_Table;
   end Test_Rules;

end Sobol_Tests;
