with Ricemath_Qmc.Generic_Radical;
with Ricemath_Qmc.Hash;

package body Ricemath_Qmc.Generic_Sobol
  with SPARK_Mode => Off  --  float result on a generic float type
is
   package R is new Ricemath_Qmc.Generic_Radical (Real);
   use type Interfaces.Unsigned_64;

   type Direction_Table is array (0 .. Max_Dimension - 1) of Direction_Row;

   Out_Reason : constant String :=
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

   --  v_k = m_k << (64 - k) of coordinate J >= 1: initial numbers from
   --  the hash, then the recurrence of the primitive polynomial Poly.
   function Directions
     (J : Natural; Degree : Natural; Poly : U64) return Direction_Row
   is
      M              : Direction_Row := [others => 0];
      Earlier, Value : U64;
   begin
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

   Directions_Of : constant Direction_Table := Make_Table;

   --  The xor of the numbers of Row over the set bits of Bits.
   function Coordinate (Bits : U64; Row : Direction_Row) return U64 is
      X : U64 := 0;
   begin
      for K in 0 .. 63 loop
         if (Interfaces.Shift_Right (Bits, K) and 1) /= 0 then
            X := X xor Row (K);
         end if;
      end loop;
      return X;
   end Coordinate;

   function Fail_Fixed (Name, Reason : String) return Fixed_Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error (Name, Reason));

   function Fail_Point (Name, Reason : String) return Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error (Name, Reason));

   function To_Point (Fixed : Fixed_Point) return Point is
   begin
      if not Fixed.OK then
         return (OK            => False,
                 Kind          => Fixed.Kind,
                 Name_Length   => Fixed.Name_Length,
                 Reason_Length => Fixed.Reason_Length,
                 Dim           => 0,
                 Err           => Fixed.Err);
      end if;
      return Result : Point (True, Invalid_Input, 0, 0, Fixed.Dim) do
         for J in 1 .. Fixed.Dim loop
            Result.Values (J) := R.Unit_From_U64 (Fixed.Values (J));
         end loop;
      end return;
   end To_Point;

   function Sobol_Point_U64 (N : U64; Dim : Natural) return Fixed_Point is
   begin
      if Dim = 0 or else Dim > Max_Dimension then
         return Fail_Fixed ("out", Out_Reason);
      end if;
      return Result : Fixed_Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            Result.Values (J) := Coordinate (N, Directions_Of (J - 1));
         end loop;
      end return;
   end Sobol_Point_U64;

   function Sobol_Point (N : U64; Dim : Natural) return Point
   is (To_Point (Sobol_Point_U64 (N, Dim)));

   --  Bit B (0 = top) of part I goes to bit Alpha * B + I; 64 bits kept.
   function Interlace
     (Parts : Direction_Row; Components : Natural) return U64
   is
      Value : U64 := 0;
      Count : Natural := 0;
   begin
      for B in 0 .. 63 loop
         for I in 0 .. Components - 1 loop
            exit when Count = 64;
            Value :=
              Interfaces.Shift_Left (Value, 1)
              or (Interfaces.Shift_Right (Parts (I), 63 - B) and 1);
            Count := Count + 1;
         end loop;
      end loop;
      return Value;
   end Interlace;

   function Interlaced_Sobol_Point_U64
     (N : U64; Alpha : U64; Dim : Natural) return Fixed_Point
   is
      Parts : Direction_Row;
      C     : Natural;
   begin
      if Alpha not in 1 .. 4 then
         return Fail_Fixed ("alpha", "the interlacing factor must be 1 to 4");
      end if;
      C := Natural (Alpha);
      if Dim = 0 or else Dim > Max_Dimension / C then
         return Fail_Fixed ("out", Out_Reason);
      end if;
      return Result : Fixed_Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            Parts := [others => 0];
            for I in 0 .. C - 1 loop
               Parts (I) := Coordinate (N, Directions_Of ((J - 1) * C + I));
            end loop;
            Result.Values (J) := Interlace (Parts, C);
         end loop;
      end return;
   end Interlaced_Sobol_Point_U64;

   function Interlaced_Sobol_Point
     (N : U64; Alpha : U64; Dim : Natural) return Point
   is (To_Point (Interlaced_Sobol_Point_U64 (N, Alpha, Dim)));

   function New_Table (Capacity, Dim : Natural) return Table_Result is
      Prefix : U64;
      Reason : constant String :=
        "must be 1 to the maximum dimension and fit the capacity";
   begin
      if Dim = 0 or else Dim > Max_Dimension or else Dim > Capacity then
         return (OK            => False,
                 Kind          => Invalid_Input,
                 Name_Length   => 3,
                 Reason_Length => Reason'Length,
                 Capacity      => Capacity,
                 Err           => Invalid_Input_Error ("dim", Reason));
      end if;
      return Result : Table_Result (True, Invalid_Input, 0, 0, Capacity) do
         Result.Table.Dim := Dim;
         for J in 1 .. Dim loop
            Prefix := 0;
            for K in 0 .. 63 loop
               Prefix := Prefix xor Directions_Of (J - 1) (K);
               Result.Table.Rows (J) (K) := Prefix;
            end loop;
         end loop;
      end return;
   end New_Table;

   function Sobol_Point_U64_With
     (Table : Sobol_Table; N : U64; Dim : Natural) return Fixed_Point is
   begin
      if Dim = 0 or else Dim > Table.Dim then
         return Fail_Fixed ("out", Out_Reason);
      end if;
      return Result : Fixed_Point (True, Invalid_Input, 0, 0, Dim) do
         for J in 1 .. Dim loop
            Result.Values (J) :=
              Coordinate (N xor Interfaces.Shift_Right (N, 1), Table.Rows (J));
         end loop;
      end return;
   end Sobol_Point_U64_With;

   function Sobol_Point_With
     (Table : Sobol_Table; N : U64; Dim : Natural) return Point
   is (To_Point (Sobol_Point_U64_With (Table, N, Dim)));

   function Trailing_Ones (N : U64) return Natural is
      Count : Natural := 0;
   begin
      while Count < 64 and then (Interfaces.Shift_Right (N, Count) and 1) /= 0
      loop
         Count := Count + 1;
      end loop;
      return Count;
   end Trailing_Ones;

   function Sobol_Points_With
     (Table : Sobol_Table; Start : U64; Count : Natural) return Point
   is
      D   : constant Natural := Table.Dim;
      N   : U64 := Start;
      Bit : Natural;
   begin
      if D /= 0 and then Count > Natural'Last / D then
         return Fail_Point
           ("count", "count times dimension must fit in usize");
      end if;
      if Count > 0 and then Start > U64'Last - U64 (Count - 1) then
         return Fail_Point ("start", "the last index must fit in u64");
      end if;
      declare
         State : U64_Array (1 .. D);
      begin
         return Result : Point (True, Invalid_Input, 0, 0, Count * D) do
            for J in 1 .. D loop
               State (J) :=
                 Coordinate
                   (Start xor Interfaces.Shift_Right (Start, 1),
                    Table.Rows (J));
            end loop;
            for Row in 0 .. Count - 1 loop
               if Row /= 0 then
                  Bit := Trailing_Ones (N);
                  for J in 1 .. D loop
                     State (J) := State (J) xor Table.Rows (J) (Bit);
                  end loop;
                  N := N + 1;
               end if;
               for J in 1 .. D loop
                  Result.Values (Row * D + J) := R.Unit_From_U64 (State (J));
               end loop;
            end loop;
         end return;
      end;
   end Sobol_Points_With;

end Ricemath_Qmc.Generic_Sobol;
