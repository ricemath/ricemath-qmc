package body Ricemath_Qmc.Generic_Float_Helpers with
    SPARK_Mode => Off  --  float arithmetic on a generic float type
is

   function Epsilon return Real
   is (Real'Scaling (1.0, 1 - Real'Machine_Mantissa));

   function Times_Pow2_Neg (Value : Real; K : Natural) return Real is
      Step      : constant Real := Real'Scaling (1.0, -60);
      Result    : Real := Value;
      Remaining : Natural := K;
   begin
      while Remaining > 60 loop
         Result := Result * Step;
         Remaining := Remaining - 60;
      end loop;
      return Result * Real'Scaling (1.0, -Remaining);
   end Times_Pow2_Neg;

end Ricemath_Qmc.Generic_Float_Helpers;
