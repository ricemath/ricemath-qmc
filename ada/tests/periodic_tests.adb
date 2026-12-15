with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Qmc.Generic_Discrepancy_Periodic;
with Ricemath_Qmc.Generic_Float_Helpers;
with Ricemath_Qmc.Hash;

package body Periodic_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   use AUnit.Assertions;
   use Ricemath_Qmc;

   generic
      type Real is digits <>;
   procedure Replay_File (File_Name : String; Eps : Long_Float);
   --  Replays both functions of the fixture file with the bound of its rows.

   procedure Replay_File (File_Name : String; Eps : Long_Float) is
      package G is new Ricemath_Qmc.Generic_Discrepancy_Periodic (Real);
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
         Wrap : constant Boolean :=
           Fixtures.Field (Row, 1) = "wrap_around_discrepancy_squared";
         R : constant G.Result :=
           (if Wrap then G.Wrap_Around_Squared (P, Dim)
            else G.Mixture_Squared (P, Dim));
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
      for Wrap in Boolean loop
         declare
            Name : constant String :=
              (if Wrap then "wrap_around_discrepancy_squared"
               else "mixture_discrepancy_squared");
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
      package G is new Ricemath_Qmc.Generic_Discrepancy_Periodic (Real);
      package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);
      Eps : constant Long_Float := Long_Float (Real'Epsilon);
      NaN : constant Real := H.From_F64 (Fixtures.Num ("nan"));

      function Fails (R : G.Result; Name : String) return Boolean
      is (not R.OK and then R.Err.Kind = Invalid_Input
          and then R.Err.Name = Name);

      function Near (R : G.Result; Want, Bound : Long_Float) return Boolean
      is (R.OK and then abs (Long_Float (R.Value) - Want) <= Bound);

      Mid : constant G.Real_Array := [0.5];
   begin
      --  Rust: dim zero, then the length, then NaN or out of range.
      Assert (Fails (G.Wrap_Around_Squared ([NaN], 0), "dim"), Label & " dim");
      Assert (Fails (G.Mixture_Squared ([0.5], 0), "dim"), Label & " dim");
      Assert (Fails (G.Wrap_Around_Squared ([0.5, 0.5, 0.5], 2), "points"),
              Label & ": length");
      Assert (Fails (G.Mixture_Squared ([], 1), "points"), Label & ": empty");
      Assert (Fails (G.Wrap_Around_Squared ([NaN], 1), "points"),
              Label & ": NaN");
      Assert (Fails (G.Mixture_Squared ([1.5], 1), "points"),
              Label & ": above one");
      Assert (Message (G.Mixture_Squared ([0.5], 0).Err)
              = "invalid input dim: must be at least 1", Label & ": text");
      --  Doc examples: 1/6 and 1/8 at one point.
      Assert (Near (G.Wrap_Around_Squared (Mid, 1), 1.0 / 6.0, Eps),
              Label & ": wrap 1/6");
      Assert (Near (G.Mixture_Squared (Mid, 1), 0.125, Eps),
              Label & ": mixture 1/8");
      for X of G.Real_Array'[0.0, 0.25, 0.5, 1.0] loop
         Assert (Near (G.Wrap_Around_Squared ([X], 1), 1.0 / 6.0, 8.0 * Eps),
                 Label & ": one point is 1/6");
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

   procedure Test_Hash (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Interfaces.Unsigned_64;
      use type Ricemath_Qmc.Hash.U64;
      Table : constant Fixtures.Table := Fixtures.Read ("integers.tsv");
      Mixes, Seeds : Natural := 0;

      function Value (Row : String; Name : String)
         return Interfaces.Unsigned_64
      is (Interfaces.Unsigned_64'Value (Fixtures.Field
            (Row, Fixtures.Column (Table, Name))));
   begin
      for Row of Table.Rows loop
         declare
            Name : constant String := Fixtures.Field (Row, 1);
         begin
            if Name = "mix64" then
               Mixes := Mixes + 1;
               Assert (Hash.Mix64 (Value (Row, "n")) = Value (Row, "o"),
                       "mix64 row " & Natural'Image (Mixes));
            elsif Name = "dimension_seed" then
               Seeds := Seeds + 1;
               Assert (Hash.Dimension_Seed (Value (Row, "n"), Value (Row, "a"))
                       = Value (Row, "o"),
                       "dimension_seed row " & Natural'Image (Seeds));
            end if;
         end;
      end loop;
      Assert (Mixes > 0 and then Seeds > 0, "hash rows found");
      --  Rust tests: not the identity, each bit matters, seeds differ.
      Assert (Hash.Mix64 (0) /= 0, "mix64 (0) is not 0");
      for Bit in 0 .. 63 loop
         Assert (Hash.Mix64 (Interfaces.Shift_Left (1, Bit)) /= Hash.Mix64 (0),
                 "each bit changes mix64");
      end loop;
      Assert (Hash.Dimension_Seed (1, 0) /= Hash.Dimension_Seed (1, 1),
              "seeds differ for j");
      Assert (Hash.Dimension_Seed (1, 0) /= Hash.Dimension_Seed (2, 0),
              "seeds differ for seed");
      Assert (Hash.Dimension_Seed (5, 0) = Hash.Mix64 (5 xor Hash.Mix64 (1)),
              "dimension seed formula");
   end Test_Hash;

end Periodic_Tests;
