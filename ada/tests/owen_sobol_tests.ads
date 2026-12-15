with AUnit.Test_Cases;

package Owen_Sobol_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   --  Replay of the fixtures of src/owen_sobol.rs and ports of its Rust tests.

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  points.tsv in Long_Float, points_f32.tsv in Float.

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Net property, seeds, error texts and the limits of the dimension.

end Owen_Sobol_Tests;
