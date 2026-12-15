with Interfaces;
with Ricemath_Qmc.Generic_Float_Helpers;

package body Ricemath_Qmc.Generic_Discrepancy
  with SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);

   One  : constant Real := H.One;
   Half : constant Real := H.Half;
   Two  : constant Real := H.From_F64 (2.0);

   --  Constants that Rust builds from an f64 are built from Long_Float.
   Third       : constant Long_Float := Long_Float (1) / Long_Float (3);
   Twelfth     : constant Long_Float := Long_Float (1) / Long_Float (12);
   Four_Thirds : constant Long_Float := Long_Float (4) / Long_Float (3);
   Thirteen_12 : constant Long_Float := Long_Float (13) / Long_Float (12);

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

   function Count (Length : Natural) return Real
   is (H.From_U64 (Interfaces.Unsigned_64 (Length)));

   --  0: valid, 1: dim, 2: length, 3: coordinate (the order of point_count).
   function Check (Points : Real_Array; Dim : Natural) return Natural is
   begin
      if Dim = 0 then
         return 1;
      elsif Points'Length < Dim or else Points'Length mod Dim /= 0 then
         return 2;
      end if;
      for X of Points loop
         if H.Is_NaN (X) or else X < H.Zero or else X > One then
            return 3;
         end if;
      end loop;
      return 0;
   end Check;

   function Failure (Code : Natural) return Result is
   begin
      case Code is
         when 1      =>
            return Fail (Invalid_Input_Error ("dim", "must be at least 1"));

         when 2      =>
            return
              Fail
                (Invalid_Input_Error
                   ("points",
                    "the length must be a non-zero multiple of dim"));

         when others =>
            return
              Fail
                (Invalid_Input_Error
                   ("points",
                    "a coordinate must lie in [0, 1] and not be NaN"));
      end case;
   end Failure;

   function Product_From_One (Factor : Real; Times : Natural) return Real is
      Value : Real := One;
   begin
      for Unused in 1 .. Times loop
         Value := Value * Factor;
      end loop;
      return Value;
   end Product_From_One;

   type Unary is not null access function (X : Real) return Real;
   type Binary is not null access function (A, B : Real) return Real;

   --  s1 over the points in order; s2 over the pairs (i, j), i outer.
   procedure Sums
     (Points : Real_Array;
      Dim    : Positive;
      F      : Unary;
      G      : Binary;
      S1, S2 : out Real)
   is
      N    : constant Natural := Points'Length / Dim;
      Prod : Real;
   begin
      S1 := H.Zero;
      S2 := H.Zero;
      for I in 0 .. N - 1 loop
         Prod := One;
         for K in 0 .. Dim - 1 loop
            Prod := Prod * F (Points (Points'First + I * Dim + K));
         end loop;
         S1 := S1 + Prod;
      end loop;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Prod := One;
            for K in 0 .. Dim - 1 loop
               Prod :=
                 Prod
                 * G
                     (Points (Points'First + I * Dim + K),
                      Points (Points'First + J * Dim + K));
            end loop;
            S2 := S2 + Prod;
         end loop;
      end loop;
   end Sums;

   function Max (A, B : Real) return Real
   is (if A >= B then A else B);
   --  Equal values take A, as in Rust.

   function L2_F (X : Real) return Real
   is (One - X * X);
   function L2_G (A, B : Real) return Real
   is (One - Max (A, B));

   function Cen_F (X : Real) return Real is
      U : constant Real := H.Absolute (X - Half);
   begin
      return One + U * Half - U * U * Half;
   end Cen_F;

   function Cen_G (A, B : Real) return Real is
      D : constant Real := H.Absolute (A - B);
   begin
      return
        One
        + H.Absolute (A - Half) * Half
        + H.Absolute (B - Half) * Half
        - D * Half;
   end Cen_G;

   function Sym_F (X : Real) return Real
   is (One + Two * X - Two * X * X);
   function Sym_G (A, B : Real) return Real
   is (One - H.Absolute (A - B));
   function Una_F (X : Real) return Real
   is (X * (One - X) / Two);
   function Una_G (A, B : Real) return Real
   is ((if A <= B then A else B) - A * B);

   function L2_Star_Squared (Points : Real_Array; Dim : Natural) return Result
   is
      Code              : constant Natural := Check (Points, Dim);
      S1, S2, N, T1, C1 : Real;
   begin
      if Code /= 0 then
         return Failure (Code);
      end if;
      N := Count (Points'Length / Dim);
      T1 := Product_From_One (H.From_F64 (Third), Dim);
      C1 := Product_From_One (Half, Dim - 1);
      Sums (Points, Dim, L2_F'Access, L2_G'Access, S1, S2);
      return Ok ((T1 - C1 * S1 / N) + S2 / (N * N));
   end L2_Star_Squared;

   function Centered_Squared (Points : Real_Array; Dim : Natural) return Result
   is
      Code          : constant Natural := Check (Points, Dim);
      S1, S2, N, T1 : Real;
   begin
      if Code /= 0 then
         return Failure (Code);
      end if;
      N := Count (Points'Length / Dim);
      T1 := Product_From_One (H.From_F64 (Thirteen_12), Dim);
      Sums (Points, Dim, Cen_F'Access, Cen_G'Access, S1, S2);
      return Ok ((T1 - Two * S1 / N) + S2 / (N * N));
   end Centered_Squared;

   function Symmetric_Squared
     (Points : Real_Array; Dim : Natural) return Result
   is
      Code              : constant Natural := Check (Points, Dim);
      S1, S2, N, T1, C2 : Real;
   begin
      if Code /= 0 then
         return Failure (Code);
      end if;
      N := Count (Points'Length / Dim);
      T1 := Product_From_One (H.From_F64 (Four_Thirds), Dim);
      C2 := Product_From_One (Two, Dim);
      Sums (Points, Dim, Sym_F'Access, Sym_G'Access, S1, S2);
      return Ok ((T1 - (Two / N) * S1) + (C2 / (N * N)) * S2);
   end Symmetric_Squared;

   function Unanchored_Squared
     (Points : Real_Array; Dim : Natural) return Result
   is
      Code          : constant Natural := Check (Points, Dim);
      S1, S2, N, T1 : Real;
   begin
      if Code /= 0 then
         return Failure (Code);
      end if;
      N := Count (Points'Length / Dim);
      T1 := Product_From_One (H.From_F64 (Twelfth), Dim);
      Sums (Points, Dim, Una_F'Access, Una_G'Access, S1, S2);
      return Ok ((T1 - (Two / N) * S1) + S2 / (N * N));
   end Unanchored_Squared;

   function Weighted
     (Points   : Real_Array;
      Dim      : Natural;
      Weights  : Real_Array;
      Centered : Boolean) return Result
   is
      Code                          : constant Natural := Check (Points, Dim);
      N, T1, S1, S2, Prod, U, F, Hh : Real;
      Pts                           : Natural;
   begin
      if Code /= 0 then
         return Failure (Code);
      end if;
      Pts := Points'Length / Dim;
      N := Count (Pts);
      if Weights'Length /= Dim then
         return Fail (Length_Mismatch_Error ("weights", Dim, Weights'Length));
      end if;
      for G of Weights loop
         if not H.Is_Finite (G) or else G < H.Zero then
            return
              Fail
                (Invalid_Input_Error
                   ("weights", "must be finite and nonnegative"));
         end if;
      end loop;
      T1 := One;
      for G of Weights loop
         T1 :=
           T1
           * (One
              + G
                / H.From_F64
                    (if Centered then Long_Float (12) else Long_Float (3)));
      end loop;
      S1 := H.Zero;
      S2 := H.Zero;
      for I in 0 .. Pts - 1 loop
         Prod := One;
         for K in 0 .. Dim - 1 loop
            declare
               X : constant Real := Points (Points'First + I * Dim + K);
            begin
               U := H.Absolute (X - Half);
               F :=
                 (if Centered
                  then U / Two - U * U / Two
                  else (One - X * X) / Two);
               Prod := Prod * (One + Weights (Weights'First + K) * F);
            end;
         end loop;
         S1 := S1 + Prod;
      end loop;
      for I in 0 .. Pts - 1 loop
         for J in 0 .. Pts - 1 loop
            Prod := One;
            for K in 0 .. Dim - 1 loop
               declare
                  A : constant Real := Points (Points'First + I * Dim + K);
                  B : constant Real := Points (Points'First + J * Dim + K);
               begin
                  Hh :=
                    (if Centered
                     then
                       H.Absolute (A - Half)
                       / Two
                       + H.Absolute (B - Half) / Two
                       - H.Absolute (A - B) / Two
                     else One - Max (A, B));
                  Prod := Prod * (One + Weights (Weights'First + K) * Hh);
               end;
            end loop;
            S2 := S2 + Prod;
         end loop;
      end loop;
      return Ok ((T1 - (Two / N) * S1) + S2 / (N * N));
   end Weighted;

   function Weighted_L2_Star_Squared
     (Points : Real_Array; Dim : Natural; Weights : Real_Array) return Result
   is (Weighted (Points, Dim, Weights, False));

   function Weighted_Centered_Squared
     (Points : Real_Array; Dim : Natural; Weights : Real_Array) return Result
   is (Weighted (Points, Dim, Weights, True));

   function Star_1D
     (Points : Real_Array; Work : in out Real_Array) return Result
   is
      Code                           : constant Natural := Check (Points, 1);
      Len                            : constant Natural := Points'Length;
      Twice, Largest, Gap, Rank, Key : Real;
      First                          : constant Integer := Work'First;
      J                              : Integer;
   begin
      if Code /= 0 then
         return Failure (Code);
      elsif Work'Length < Len then
         return Fail (Length_Mismatch_Error ("work", Len, Work'Length));
      end if;
      Work (First .. First + Len - 1) := Points;
      for I in First + 1 .. First + Len - 1 loop
         --  insertion sort
         Key := Work (I);
         J := I - 1;
         while J >= First and then Work (J) > Key loop
            Work (J + 1) := Work (J);
            J := J - 1;
         end loop;
         Work (J + 1) := Key;
      end loop;
      Twice := Count (Len) + Count (Len);
      Largest := H.Zero;
      for I in 0 .. Len - 1 loop
         Rank := Count (I) + One;
         Gap := Work (First + I) - (Rank + Rank - One) / Twice;
         Gap := (if Gap < H.Zero then H.Zero - Gap else Gap);
         if Gap > Largest then
            Largest := Gap;
         end if;
      end loop;
      return Ok (One / Twice + Largest);
   end Star_1D;

end Ricemath_Qmc.Generic_Discrepancy;
