with AUnit.Test_Cases;

package Discrepancy_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   --  Replay of the fixtures of src/discrepancy.rs and ports of its tests.

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  discrepancy.tsv in Long_Float and discrepancy_f32.tsv in Float.

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Error order, error texts and known values, for Float and Long_Float.

end Discrepancy_Tests;
