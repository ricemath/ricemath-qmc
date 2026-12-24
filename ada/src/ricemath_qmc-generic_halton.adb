with Ricemath_Qmc.Generic_Radical;

package body Ricemath_Qmc.Generic_Halton
  with SPARK_Mode => Off  --  float result on a generic float type
is
   use type Interfaces.Unsigned_64;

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

   function Fail (Name, Reason : String) return Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error (Name, Reason));

   function Halton_Points (Start : U64; Dim, Length : Natural) return Point is
      Rows : Natural;
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return Fail ("dim", "must be 1 to the maximum dimension");
      elsif Length mod Dim /= 0 then
         return Fail ("out", "the length must be a multiple of dim");
      end if;
      Rows := Length / Dim;
      if Rows > 0 and then Start > U64'Last - U64 (Rows - 1) then
         return Fail ("start", "the last index must fit in u64");
      end if;
      return
         Result : Point :=
           (OK            => True,
            Kind          => Invalid_Input,
            Name_Length   => 0,
            Reason_Length => 0,
            Dim           => Length,
            Values        => [others => 0.0])
      do
         for Row in 0 .. Rows - 1 loop
            declare
               P : constant Point := Halton_Point (Start + U64 (Row), Dim);
            begin
               Result.Values (Row * Dim + 1 .. Row * Dim + Dim) := P.Values;
            end;
         end loop;
      end return;
   end Halton_Points;

   function Hammersley_Point (I, N_Points : U64; Dim : Natural) return Point
   is
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return
           Fail
             ("out",
              "the length (the dimension) must be 1 to the maximum dimension");
      elsif N_Points = 0 then
         return Fail ("n_points", "must be positive");
      elsif I >= N_Points then
         return Fail ("i", "must be below n_points");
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
         Result.Values (1) := R.Truncate_Ratio (R.U128 (I), R.U128 (N_Points));
         for J in 2 .. Dim loop
            declare
               F : constant R.Fraction :=
                 R.Digits_Reversed (I, R.U32 (Primes (J - 1)));
            begin
               Result.Values (J) := R.Truncate_Ratio (F.Num, F.Den);
            end;
         end loop;
      end return;
   end Hammersley_Point;

end Ricemath_Qmc.Generic_Halton;
