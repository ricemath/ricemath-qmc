with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Ricemath_Qmc.Generic_Discrepancy;
with Ricemath_Qmc.Generic_Float_Helpers;

package body Discrepancy_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   use AUnit.Assertions;
   use Ricemath_Qmc;

   generic
      type Real is digits <>;
   procedure Replay_File (File_Name : String; Eps : Long_Float);
   --  Replays both functions of the fixture file with the bound of its rows.

   procedure Replay_File (File_Name : String; Eps : Long_Float) is
      package G is new Ricemath_Qmc.Generic_Discrepancy (Real);
      package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);
      Sets   : constant Fixtures.Table := Fixtures.Read ("sets.tsv");
      Data   : constant Fixtures.Table := Fixtures.Read (File_Name);
      Counts : Fixtures.Report;

      function Points_Of
        (Name : String; Count, Dim : Positive; Reversed : Boolean)
         return G.Real_Array
      is
         Result : G.Real_Array (1 .. Count * Dim);
         Index  : Natural := 0;
      begin
         for Row of Sets.Rows loop
            if Fixtures.Field (Row, 1) = Name then
               declare
                  Text  : constant String := Fixtures.Field (Row, 3);
                  Start : Positive := Text'First;
                  Slot  : Natural := 0;
                  Base  : constant Natural :=
                    (if Reversed then Count - 1 - Index else Index) * Dim;
               begin
                  for Pos in Text'First .. Text'Last + 1 loop
                     if Pos > Text'Last or else Text (Pos) = ',' then
                        Slot := Slot + 1;
                        Result (Base + Slot) :=
                          H.From_F64 (Fixtures.Num (Text (Start .. Pos - 1)));
                        Start := Pos + 1;
                     end if;
                  end loop;
                  Assert (Slot = Dim, "set row has dim coordinates");
               end;
               Index := Index + 1;
            end if;
         end loop;
         Assert (Index = Count, "set has n rows");
         return Result;
      end Points_Of;

      procedure Evaluate
        (Row : String; Reverse_Order : Boolean; Value : out Long_Float;
         Code : out Ada.Strings.Unbounded.Unbounded_String)
      is
         Count : constant Positive :=
           Positive'Value (Fixtures.Field (Row, Fixtures.Column (Data, "n")));
         Dim   : constant Positive :=
           Positive'Value (Fixtures.Field (Row, Fixtures.Column (Data, "dim")));
         P : constant G.Real_Array :=
           Points_Of
             (Fixtures.Field (Row, Fixtures.Column (Data, "set")), Count, Dim,
              Reverse_Order);
         Star : constant Boolean :=
           Fixtures.Field (Row, 1) = "l2_star_discrepancy_squared";
         R : constant G.Result :=
           (if Star then G.L2_Star_Squared (P, Dim) else G.Centered_Squared (P, Dim));
      begin
         Code := Ada.Strings.Unbounded.Null_Unbounded_String;
         Value := 0.0;
         if R.OK then
            Value := H.To_F64 (R.Value);
         else
            Code := Ada.Strings.Unbounded.To_Unbounded_String
              ("invalid:" & R.Err.Name);
         end if;
      end Evaluate;
   begin
      for Star in Boolean loop
         declare
            Name : constant String :=
              (if Star then "l2_star_discrepancy_squared"
               else "centered_discrepancy_squared");
         begin
            Fixtures.Replay (Data, Name, Eps, Evaluate'Access, Counts);
            Assert (Counts.Rows = 12 and then Counts.X_Rows = 12,
                    File_Name & " " & Name & ": 12 rows with a scipy value");
         end;
      end loop;
   end Replay_File;

   procedure Replay_F64 is new Replay_File (Long_Float);
   procedure Replay_F32 is new Replay_File (Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_F64 ("discrepancy.tsv", 2.0 ** (-52));
      Replay_F32 ("discrepancy_f32.tsv", 2.0 ** (-23));
   end Test_Replay;

   generic
      type Real is digits <>;
   procedure Rules (Label : String);

   procedure Rules (Label : String) is
      package G is new Ricemath_Qmc.Generic_Discrepancy (Real);
      package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);
      use type G.Real_Array;
      Eps : constant Long_Float := Long_Float (Real'Epsilon);
      NaN : constant Real := H.From_F64 (Fixtures.Num ("nan"));

      function Fails
        (R : G.Result; Kind : Error_Kind; Name : String) return Boolean
      is (not R.OK and then R.Err.Kind = Kind and then R.Err.Name = Name);

      function Near (R : G.Result; Want, Bound : Long_Float) return Boolean
      is (R.OK and then abs (Long_Float (R.Value) - Want) <= Bound);

      Mid  : constant G.Real_Array := [0.5];
      Bad1 : constant G.Result := G.L2_Star_Squared ([NaN], 0);
      Bad2 : constant G.Result := G.Centered_Squared ([0.5, 0.5, 0.5], 2);
      Bad3 : constant G.Result := G.Symmetric_Squared ([1.5], 1);
      Bad4 : constant G.Result := G.Unanchored_Squared ([NaN], 1);
      Work : G.Real_Array := [9.0, 9.0];
      Eight : G.Real_Array (1 .. 8);
   begin
      --  Rust: dim zero, bad length and bad coordinate, in this order.
      Assert (Fails (Bad1, Invalid_Input, "dim"), Label & ": dim first");
      Assert (Fails (Bad2, Invalid_Input, "points"), Label & ": length");
      Assert (Fails (Bad3, Invalid_Input, "points"), Label & ": above one");
      Assert (Fails (Bad4, Invalid_Input, "points"), Label & ": NaN");
      Assert (not G.Centered_Squared ([], 1).OK, Label & ": empty");
      Assert (Message (Bad1.Err) = "invalid input dim: must be at least 1",
              Label & ": text");
      --  Weights: length, then values; the points checks come first.
      Assert (Fails (G.Weighted_L2_Star_Squared (Mid, 1, [1.0, 2.0]),
                     Length_Mismatch, "weights"), Label & ": weights length");
      Assert (Fails (G.Weighted_Centered_Squared (Mid, 1, [-1.0]),
                     Invalid_Input, "weights"), Label & ": weights negative");
      Assert (Fails (G.Weighted_Centered_Squared (Mid, 1, [NaN]),
                     Invalid_Input, "weights"), Label & ": weights NaN");
      Assert (Fails (G.Weighted_L2_Star_Squared ([2.0], 1, [-1.0]),
                     Invalid_Input, "points"), Label & ": points first");
      --  Work: too short, unchanged on error.
      Assert (Fails (G.Star_1D ([0.5, 0.5, 0.5], Work),
                     Length_Mismatch, "work") and then Work = [9.0, 9.0],
              Label & ": work");
      --  Known values (doc examples and the Rust tests).
      Assert (Near (G.L2_Star_Squared (Mid, 1), 1.0 / 12.0, Eps), "l2 1/12");
      Assert (Near (G.Centered_Squared (Mid, 1), 1.0 / 12.0, Eps), "cen 1/12");
      Assert (Near (G.Symmetric_Squared (Mid, 1), 1.0 / 3.0, Eps), "sym 1/3");
      Assert (Near (G.Unanchored_Squared (Mid, 1), 1.0 / 12.0, Eps), "una");
      Assert (Near (G.Weighted_L2_Star_Squared (Mid, 1, [2.0]), 1.0 / 6.0,
                    8.0 * Eps), "weighted l2");
      Assert (Near (G.Weighted_Centered_Squared (Mid, 1, [0.0]), 0.0, 0.0),
              "weighted zero weight");
      Assert (Near (G.Star_1D ([0.25, 0.75], Work), 0.25, 0.0), "star 1d");
      for I in Eight'Range loop
         Eight (I) := Real (2 * I - 1) / 16.0;
      end loop;
      Assert (Near (G.L2_Star_Squared (Eight, 1), 1.0 / 768.0, 64.0 * Eps),
              Label & ": eight midpoints");
      for I in 0 .. 256 loop
         Assert (Near (G.Unanchored_Squared ([Real (I) / 256.0], 1),
                       1.0 / 12.0, 16.0 * Eps), "unanchored single point");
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

end Discrepancy_Tests;
