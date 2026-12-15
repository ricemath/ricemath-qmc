with Ricemath_Qmc.Generic_Float_Helpers;

package body Ricemath_Qmc.Generic_Radical
  with SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;

   package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);

   function Truncate_Ratio (Num, Den : U128) return Real is
      Rem_Part              : U128 := Num;
      Q                     : U64 := 0;
      Digits_Done, Position : Natural := 0;
      One                   : Boolean;
   begin
      if Num = 0 then
         return 0.0;
      end if;
      loop
         Position := Position + 1;
         One := Rem_Part >= Den - Rem_Part;
         Rem_Part :=
           (if One then Rem_Part - (Den - Rem_Part) else Rem_Part + Rem_Part);
         if Digits_Done > 0 or else One then
            Q := Q * 2 + (if One then 1 else 0);
            Digits_Done := Digits_Done + 1;
         end if;
         exit when
           Digits_Done = H.Mantissa_Digits
           or else Position = H.Least_Position
           or else Rem_Part = 0;
      end loop;
      return H.Times_Pow2_Neg (H.From_U64 (Q), Position);
   end Truncate_Ratio;

   function Reverse_Bits (X : U64) return U64 is
      Rest   : U64 := X;
      Result : U64 := 0;
   begin
      for Unused in 1 .. 64 loop
         Result := Interfaces.Shift_Left (Result, 1) or (Rest and 1);
         Rest := Interfaces.Shift_Right (Rest, 1);
      end loop;
      return Result;
   end Reverse_Bits;

   function Digits_Reversed (N : U64; Base : U32) return Fraction is
      B   : constant U128 := U128 (Base);
      M   : U64 := N;
      Num : U128 := 0;
      Den : U128 := 1;
   begin
      while M > 0 loop
         Num := Num * B + U128 (M mod U64 (Base));
         M := M / U64 (Base);
         Den := Den * B;
      end loop;
      return
        (OK            => True,
         Kind          => Invalid_Input,
         Name_Length   => 0,
         Reason_Length => 0,
         Num           => Num,
         Den           => Den);
   end Digits_Reversed;

   function Radical_Inverse_Exact (N : U64; Base : U32) return Fraction is
   begin
      if Base < 2 then
         return
           (OK            => False,
            Kind          => Invalid_Input,
            Name_Length   => 4,
            Reason_Length => 18,
            Err           =>
              Invalid_Input_Error ("base", "must be at least 2"));
      end if;
      return Digits_Reversed (N, Base);
   end Radical_Inverse_Exact;

   function Radical_Inverse (N : U64; Base : U32) return Scalar is
      F : constant Fraction := Radical_Inverse_Exact (N, Base);
   begin
      if not F.OK then
         return
           (OK            => False,
            Kind          => F.Kind,
            Name_Length   => F.Name_Length,
            Reason_Length => F.Reason_Length,
            Err           => F.Err);
      end if;
      return
        (OK            => True,
         Kind          => Invalid_Input,
         Name_Length   => 0,
         Reason_Length => 0,
         Value         => Truncate_Ratio (F.Num, F.Den));
   end Radical_Inverse;

   function Unit_From_U64 (X : U64) return Real
   is (Truncate_Ratio (U128 (X), 2**64));

   function Van_Der_Corput (N : U64) return Real
   is (Unit_From_U64 (Reverse_Bits (N)));

end Ricemath_Qmc.Generic_Radical;
