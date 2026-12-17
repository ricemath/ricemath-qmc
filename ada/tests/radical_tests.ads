with AUnit.Test_Cases;

package Radical_Tests with
    SPARK_Mode => Off  --  tests use IEEE float arithmetic and AUnit
is
   --  Replay of the fixtures of src/radical.rs, src/owen.rs, src/halton.rs
   --  and ports of their Rust tests.

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  points.tsv in Long_Float, points_f32.tsv in Float, integers.tsv.

   procedure Test_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Error texts, known values, truncation, bijection of the scrambling.

end Radical_Tests;
