with AUnit.Test_Cases;

package Sobol_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   --  Replay of the fixtures of src/sobol.rs and ports of its Rust tests.

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  sobol_point in Long_Float and Float, sobol_point_u64 (integers.tsv).

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Net property, van der Corput, errors, interlacing and the table.

end Sobol_Tests;
