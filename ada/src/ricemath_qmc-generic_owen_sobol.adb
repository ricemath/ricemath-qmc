with Ricemath_Qmc.Generic_Owen;
with Ricemath_Qmc.Generic_Radical;
with Ricemath_Qmc.Hash;

package body Ricemath_Qmc.Generic_Owen_Sobol
  with SPARK_Mode => Off  --  float result on a generic float type
is
   package R is new Ricemath_Qmc.Generic_Radical (Real);
   package O is new Ricemath_Qmc.Generic_Owen (Real);
   use type Interfaces.Unsigned_64;

   type Direction_Row is array (0 .. 63) of U64;
   type Direction_Table is array (0 .. Max_Dimension - 1) of Direction_Row;

   Reason : constant String :=
     "the length (the dimension) must be 1 to the maximum dimension";

   function Is_Primitive (Poly : U64; Degree : Natural) return Boolean is
      Order : constant U64 := Interfaces.Shift_Left (1, Degree) - 1;
      X     : U64 := 1;
      K     : U64 := 1;
   begin
      while K <= Order loop
         X := Interfaces.Shift_Left (X, 1);
         if (X and Interfaces.Shift_Left (1, Degree)) /= 0 then
            X := X xor Poly;
         end if;
         if X = 1 then
            return K = Order;
         end if;
         K := K + 1;
      end loop;
      return False;
   end Is_Primitive;

   function Directions
     (J : Natural; Degree : Natural; Poly : U64) return Direction_Row
   is
      M              : Direction_Row := [others => 0];
      Earlier, Value : U64;
   begin
      --  M (K - 1) holds m_K of the plan: initial numbers, then recurrence.
      for K in 1 .. Degree loop
         M (K - 1) :=
           2
           * (Hash.Mix64 (Interfaces.Shift_Left (U64 (J), 8) or U64 (K))
              mod Interfaces.Shift_Left (1, K - 1))
           + 1;
      end loop;
      for K in Degree + 1 .. 64 loop
         Earlier := M (K - Degree - 1);
         Value := Earlier xor Interfaces.Shift_Left (Earlier, Degree);
         for I in 1 .. Degree - 1 loop
            if (Interfaces.Shift_Right (Poly, Degree - I) and 1) /= 0 then
               Value := Value xor Interfaces.Shift_Left (M (K - I - 1), I);
            end if;
         end loop;
         M (K - 1) := Value;
      end loop;
      for K in 0 .. 63 loop
         M (K) := Interfaces.Shift_Left (M (K), 63 - K);
      end loop;
      return M;
   end Directions;

   function Make_Table return Direction_Table is
      T      : Direction_Table := [others => [others => 0]];
      J      : Natural := 1;
      Degree : Natural := 1;
      Poly   : U64;
   begin
      for K in 0 .. 63 loop
         T (0) (K) := Interfaces.Shift_Left (1, 63 - K);
      end loop;
      while J < Max_Dimension loop
         Poly := Interfaces.Shift_Left (1, Degree) or 1;
         while Poly < Interfaces.Shift_Left (1, Degree + 1)
           and then J < Max_Dimension
         loop
            if Is_Primitive (Poly, Degree) then
               T (J) := Directions (J, Degree, Poly);
               J := J + 1;
            end if;
            Poly := Poly + 2;
         end loop;
         Degree := Degree + 1;
      end loop;
      return T;
   end Make_Table;

   Table : constant Direction_Table := Make_Table;

   --  Sobol coordinate J of the point N: xor of the numbers of the set bits.
   function Coordinate (N : U64; J : Natural) return U64 is
      X : U64 := 0;
   begin
      for K in 0 .. 63 loop
         if (Interfaces.Shift_Right (N, K) and 1) /= 0 then
            X := X xor Table (J) (K);
         end if;
      end loop;
      return X;
   end Coordinate;

   function Bad_Dim return Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => 3,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error ("out", Reason));

   function Bad_Dim_Fixed return Fixed_Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => 3,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error ("out", Reason));

   function Owen_Sobol_Point (N, Seed : U64; Dim : Natural) return Point is
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return Bad_Dim;
      end if;
      return Result : Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            Result.Values (J) :=
              R.Unit_From_U64
                (O.Owen_Scramble_U64
                   (Coordinate (N, J - 1),
                    Hash.Dimension_Seed (Seed, U64 (J - 1))));
         end loop;
      end return;
   end Owen_Sobol_Point;

   function Digital_Shift_Sobol_Point
     (N, Seed : U64; Dim : Natural) return Point is
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return Bad_Dim;
      end if;
      return Result : Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            Result.Values (J) :=
              R.Unit_From_U64
                (Coordinate (N, J - 1)
                 xor Hash.Mix64 (Hash.Dimension_Seed (Seed, U64 (J - 1))));
         end loop;
      end return;
   end Digital_Shift_Sobol_Point;

   --  Linear matrix scramble of X with the seed S, without the shift.
   function Lms (X, S : U64) return U64 is
      Y, W, Mask, Masked : U64;
      Bit                : U64;
      Parity             : U64;
   begin
      Y := 0;
      for Row in 0 .. 63 loop
         Mask :=
           (if Row = 0 then 0 else Interfaces.Shift_Left (U64'Last, 64 - Row));
         W := Hash.Mix64 (S xor Hash.Mix64 (U64 (Row) + 1)) and Mask;
         Masked := X and W;
         Parity := 0;
         while Masked /= 0 loop
            Parity := Parity xor 1;
            Masked := Masked and (Masked - 1);
         end loop;
         Bit := (Interfaces.Shift_Right (X, 63 - Row) and 1) xor Parity;
         Y := Y or Interfaces.Shift_Left (Bit, 63 - Row);
      end loop;
      return Y;
   end Lms;

   function Lms_Sobol_Point_U64
     (N, Seed : U64; Dim : Natural) return Fixed_Point
   is
      S : U64;
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return Bad_Dim_Fixed;
      end if;
      return Result : Fixed_Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            S := Hash.Dimension_Seed (Seed, U64 (J - 1));
            Result.Values (J) :=
              Lms (Coordinate (N, J - 1), S) xor Hash.Mix64 (S);
         end loop;
      end return;
   end Lms_Sobol_Point_U64;

   function Lms_Sobol_Point (N, Seed : U64; Dim : Natural) return Point is
      Fixed : constant Fixed_Point := Lms_Sobol_Point_U64 (N, Seed, Dim);
   begin
      if not Fixed.OK then
         return Bad_Dim;
      end if;
      return Result : Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            Result.Values (J) := R.Unit_From_U64 (Fixed.Values (J));
         end loop;
      end return;
   end Lms_Sobol_Point;

end Ricemath_Qmc.Generic_Owen_Sobol;
