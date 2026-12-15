with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;

package body Ricemath_Qmc.Generic_Discrepancy_Periodic
  with SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);

   One  : constant Real := H.One;
   Half : constant Real := H.Half;

   --  Constants that Rust builds from an f64 are built from Long_Float.
   Four_Thirds     : constant Long_Float := Long_Float (4) / Long_Float (3);
   Nineteen_12     : constant Long_Float := Long_Float (19) / Long_Float (12);
   Five_Thirds     : constant Long_Float := Long_Float (5) / Long_Float (3);
   Fifteen_Eighths : constant Long_Float := Long_Float (15) / Long_Float (8);

   function Ok (Value : Real) return Result
   is (OK            => True,
       Kind          => Invalid_Input,
       Name_Length   => 0,
       Reason_Length => 0,
       Value         => Value);

   function Fail (E : Error) return Result
   is (OK            => False,
       Kind          => E.Kind,
       Name_Length   => E.Name_Length,
       Reason_Length => E.Reason_Length,
       Err           => E);

   --  Rust check_points: the error, or Ok when every check passes.
   function Check (Points : Real_Array; Dim : Natural) return Result is
   begin
      if Dim = 0 then
         return Fail (Invalid_Input_Error ("dim", "must be at least 1"));
      elsif Points'Length < Dim or else Points'Length mod Dim /= 0 then
         return
           Fail
             (Invalid_Input_Error
                ("points",
                 "the length must be at least the dimension and a "
                 & "multiple of it"));
      end if;
      for X of Points loop
         if H.Is_NaN (X) or else X < H.Zero or else X > One then
            return
              Fail
                (Invalid_Input_Error
                   ("points",
                    "each coordinate must not be NaN and must lie in "
                    & "[0, 1]"));
         end if;
      end loop;
      return Ok (H.Zero);
   end Check;

   function Power (Factor : Real; Times : Natural) return Real is
      Value : Real := One;
   begin
      for Unused in 1 .. Times loop
         Value := Value * Factor;
      end loop;
      return Value;
   end Power;

   function Wrap_Around_Squared
     (Points : Real_Array; Dim : Natural) return Result
   is
      Checked : constant Result := Check (Points, Dim);
   begin
      if not Checked.OK then
         return Checked;
      end if;
      declare
         N            : constant Natural := Points'Length / Dim;
         NR           : constant Real :=
           H.From_U64 (Interfaces.Unsigned_64 (N));
         T1           : constant Real :=
           -Power (H.From_F64 (Four_Thirds), Dim);
         Three_Halves : constant Real := H.From_F64 (1.5);
         S2           : Real := H.Zero;
         Prod, D      : Real;
      begin
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               Prod := One;
               for K in 1 .. Dim loop
                  D :=
                    H.Absolute
                      (Points (Points'First + I * Dim + K - 1)
                       - Points (Points'First + J * Dim + K - 1));
                  Prod := Prod * (Three_Halves - D * (One - D));
               end loop;
               S2 := S2 + Prod;
            end loop;
         end loop;
         return Ok ((T1 - H.Zero) + S2 / (NR * NR));
      end;
   end Wrap_Around_Squared;

   function Mixture_Squared (Points : Real_Array; Dim : Natural) return Result
   is
      Checked : constant Result := Check (Points, Dim);
   begin
      if not Checked.OK then
         return Checked;
      end if;
      declare
         N                        : constant Natural := Points'Length / Dim;
         NR                       : constant Real :=
           H.From_U64 (Interfaces.Unsigned_64 (N));
         T1                       : constant Real :=
           Power (H.From_F64 (Nineteen_12), Dim);
         F_Thirds                 : constant Real := H.From_F64 (Five_Thirds);
         Quarter                  : constant Real := H.From_F64 (0.25);
         F_Eighths                : constant Real :=
           H.From_F64 (Fifteen_Eighths);
         Three_Q                  : constant Real := H.From_F64 (0.75);
         Two                      : constant Real := H.From_F64 (2.0);
         S1, S2                   : Real := H.Zero;
         Prod, U, D, UA, UB, A, B : Real;
      begin
         for I in 0 .. N - 1 loop
            Prod := One;
            for K in 1 .. Dim loop
               U :=
                 H.Absolute (Points (Points'First + I * Dim + K - 1) - Half);
               Prod := Prod * ((F_Thirds - U * Quarter) - (U * U) * Quarter);
            end loop;
            S1 := S1 + Prod;
         end loop;
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               Prod := One;
               for K in 1 .. Dim loop
                  A := Points (Points'First + I * Dim + K - 1);
                  B := Points (Points'First + J * Dim + K - 1);
                  D := H.Absolute (A - B);
                  UA := H.Absolute (A - Half);
                  UB := H.Absolute (B - Half);
                  --  Subtractions and the final addition, each from the left.
                  Prod :=
                    Prod
                    * ((((F_Eighths - UA * Quarter) - UB * Quarter)
                        - D * Three_Q)
                       + (D * D) * Half);
               end loop;
               S2 := S2 + Prod;
            end loop;
         end loop;
         return Ok ((T1 - Two * S1 / NR) + S2 / (NR * NR));
      end;
   end Mixture_Squared;

end Ricemath_Qmc.Generic_Discrepancy_Periodic;
