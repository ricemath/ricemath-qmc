package body Ricemath_Qmc.Generic_Float_Helpers
  with SPARK_Mode => Off  --  float arithmetic on a generic float type
is

   function Epsilon return Real is
   begin
      return Real'Scaling (1.0, 1 - Real'Machine_Mantissa);
   end Epsilon;

   function From_F64 (Value : Long_Float) return Real is
   begin
      return Real (Value);
   end From_F64;

   function From_U64 (Value : Interfaces.Unsigned_64) return Real is
   begin
      return Real (Value);
   end From_U64;

   function To_F64 (Value : Real) return Long_Float is
   begin
      return Long_Float (Value);
   end To_F64;

   function Absolute (Value : Real) return Real is
   begin
      return abs Value;
   end Absolute;

   function Is_NaN (Value : Real) return Boolean is
   begin
      return Value /= Value;
   end Is_NaN;

   function Is_Finite (Value : Real) return Boolean is
   begin
      return Value = Value and then abs Value <= Real'Last;
   end Is_Finite;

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
