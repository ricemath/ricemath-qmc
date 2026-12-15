with Ricemath_Qmc.Generic_Radical;

package body Ricemath_Qmc.Generic_Halton
  with SPARK_Mode => Off  --  float result on a generic float type
is
   package R is new Ricemath_Qmc.Generic_Radical (Real);

   type Prime_Array is array (1 .. Max_Dimension) of Positive;

   function Make_Primes return Prime_Array is
      Result   : Prime_Array := [others => 2];
      Count    : Natural := 0;
      Cand     : Positive := 2;
      Is_Prime : Boolean;
   begin
      while Count < Max_Dimension loop
         Is_Prime := True;
         for K in 1 .. Count loop
            exit when Result (K) * Result (K) > Cand;
            if Cand mod Result (K) = 0 then
               Is_Prime := False;
               exit;
            end if;
         end loop;
         if Is_Prime then
            Count := Count + 1;
            Result (Count) := Cand;
         end if;
         Cand := Cand + 1;
      end loop;
      return Result;
   end Make_Primes;

   Primes : constant Prime_Array := Make_Primes;

   function Nth_Prime (J : Natural) return Prime is
   begin
      if J >= Max_Dimension then
         return
           (OK            => False,
            Kind          => Invalid_Input,
            Name_Length   => 1,
            Reason_Length => 27,
            Err           =>
              Invalid_Input_Error ("j", "must be below MAX_DIMENSION"));
      end if;
      return
        (OK            => True,
         Kind          => Invalid_Input,
         Name_Length   => 0,
         Reason_Length => 0,
         Value         => Primes (J + 1));
   end Nth_Prime;

   function Halton_Point (N : U64; Dim : Natural) return Point is
      Text : constant String :=
        "the length (the dimension) must be 1 to the maximum dimension";
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return
           (OK            => False,
            Kind          => Invalid_Input,
            Name_Length   => 3,
            Reason_Length => Text'Length,
            Dim           => 0,
            Err           => Invalid_Input_Error ("out", Text));
      end if;
      return
         Result : Point :=
           (OK            => True,
            Kind          => Invalid_Input,
            Name_Length   => 0,
            Reason_Length => 0,
            Dim           => Dim,
            Values        => [others => 0.0])
      do
         for J in 1 .. Dim loop
            declare
               F : constant R.Fraction :=
                 R.Digits_Reversed (N, R.U32 (Primes (J)));
            begin
               Result.Values (J) := R.Truncate_Ratio (F.Num, F.Den);
            end;
         end loop;
      end return;
   end Halton_Point;

end Ricemath_Qmc.Generic_Halton;
