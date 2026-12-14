--  The public constants of the crate as values of the float type Real.

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Constants with
    SPARK_Mode => Off  --  Real is a generic float type
is
   Max_Dimension_Real : constant Real := Real (Ricemath_Qmc.Max_Dimension);
end Ricemath_Qmc.Generic_Constants;
