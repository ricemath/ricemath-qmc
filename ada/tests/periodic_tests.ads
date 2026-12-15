with AUnit.Test_Cases;

package Periodic_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   --  Replay of the fixtures of src/discrepancy_periodic.rs and src/hash.rs
   --  and ports of the Rust tests of both modules.

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  discrepancy.tsv in Long_Float and discrepancy_f32.tsv in Float.

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Error order, error texts and known values, for Float and Long_Float.

   procedure Test_Hash (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Every Mix64 and Dimension_Seed row of integers.tsv, and the Rust tests.

end Periodic_Tests;
