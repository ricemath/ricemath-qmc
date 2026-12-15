with AUnit.Test_Cases;

package Permuted_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   --  Replay of the fixtures of src/permuted.rs and ports of its Rust tests.

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  points.tsv in Long_Float, points_f32.tsv in Float.

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Error texts, stratification, leaps and the permuted functions.

end Permuted_Tests;
