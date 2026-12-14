with AUnit.Reporters.Text;
with AUnit.Run;
with Ada.Command_Line;
with Ricemath_Qmc_Suite;

procedure Test_Main is
   function Runner is new AUnit.Run.Test_Runner_With_Status
     (Ricemath_Qmc_Suite.Suite);
   Reporter : AUnit.Reporters.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
