with AUnit.Reporters.Text;
with AUnit.Run;
with Ricemath_Qmc_Suite;
with GNAT.OS_Lib;

procedure Test_Main is
   procedure Runner is new AUnit.Run.Test_Runner (Ricemath_Qmc_Suite.Suite);
   Reporter : AUnit.Reporters.Text.Text_Reporter;
begin
   Runner (Reporter);
   if not Ricemath_Qmc_Suite.All_Passed then
      GNAT.OS_Lib.OS_Exit (1);
   end if;
end Test_Main;
