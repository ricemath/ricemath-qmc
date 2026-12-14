with Ricemath_Qmc_Tests;

package body Ricemath_Qmc_Suite is
   type Case_Access is access Ricemath_Qmc_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_Access'(new Ricemath_Qmc_Tests.Test_Case));
      return Result;
   end Suite;
end Ricemath_Qmc_Suite;
