with Ricemath_Qmc.Generic_Halton;
with Ricemath_Qmc.Generic_Radical;
with Ricemath_Qmc.Hash;

package body Ricemath_Qmc.Generic_Permuted
  with SPARK_Mode => Off  --  float result on a generic float type
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;

   package R is new Ricemath_Qmc.Generic_Radical (Real);
   package T is new Ricemath_Qmc.Generic_Halton (Real);
   use type R.U128;

   Out_Text : constant String :=
     "the length (the dimension) must be 1 to the maximum dimension";

   function Fail_Scalar (Name, Reason : String) return Scalar
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Err           => Invalid_Input_Error (Name, Reason));

   function Fail_Point (Name, Reason : String) return Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error (Name, Reason));

   function Ok_Scalar (Value : Real) return Scalar
   is (OK            => True,
       Kind          => Invalid_Input,
       Name_Length   => 0,
       Reason_Length => 0,
       Value         => Value);

   function Is_Prime (Base : U32) return Boolean is
      D : U32 := 2;
   begin
      if Base < 2 then
         return False;
      end if;
      while D * D <= Base loop
         if Base mod D = 0 then
            return False;
         end if;
         D := D + 1;
      end loop;
      return True;
   end Is_Prime;

   --  True when Base is one of the first Count primes (largest Limit).
   function Is_Base (Base : U32; Limit : U32) return Boolean
   is (Base <= Limit and then Is_Prime (Base));

   --  The least J with Base**J >= 2**64, as the loop of the Rust code.
   function Digit_Count (Base : U32) return Natural is
      Den   : R.U128 := 1;
      Count : Natural := 0;
   begin
      while Den < 2**64 loop
         Den := Den * R.U128 (Base);
         Count := Count + 1;
      end loop;
      return Count;
   end Digit_Count;

   function Dim_Failure (Dim, Max : Natural) return Boolean
   is (Dim = 0 or else Dim > Max);

   function Scrambled_Radical_Inverse
     (N : U64; Base : U32; Seed : U64) return Scalar
   is
      B                 : constant U64 := U64 (Base);
      Index             : U64 := N;
      Num               : R.U128 := 0;
      Den               : R.U128 := 1;
      H, A, C, D, Digit : U64;
   begin
      if not Is_Base (Base, 7919) then
         return Fail_Scalar ("base", "must be one of the first 1000 primes");
      end if;
      for I in 0 .. Digit_Count (Base) - 1 loop
         D := Index mod B;
         Index := Index / B;
         H := Hash.Mix64 (Seed xor Hash.Mix64 (U64 (I)));
         A := (if Base > 2 then 1 + (H mod (B - 1)) else 1);
         C := Interfaces.Shift_Right (H, 32) mod B;
         Digit := (A * D + C) mod B;
         Num := Num * R.U128 (B) + R.U128 (Digit);
         Den := Den * R.U128 (B);
      end loop;
      return Ok_Scalar (R.Truncate_Ratio (Num, Den));
   end Scrambled_Radical_Inverse;

   function Scrambled_Halton_Point
     (N : U64; Seed : U64; Dim : Natural) return Point is
   begin
      if Dim_Failure (Dim, Max_Dimension) then
         return Fail_Point ("out", Out_Text);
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
            Result.Values (J) :=
              Scrambled_Radical_Inverse
                (N,
                 U32 (T.Nth_Prime (J - 1).Value),
                 Hash.Dimension_Seed (Seed, U64 (J - 1)))
                .Value;
         end loop;
      end return;
   end Scrambled_Halton_Point;

   --  The exact radical inverse of a 128-bit index. Fits is False when the
   --  denominator would exceed Base * 2**64 or not fit in 128 bits.
   procedure Radical_Inverse_Wide
     (Index : R.U128; Base : U32; Num, Den : out R.U128; Fits : out Boolean)
   is
      B     : constant R.U128 := R.U128 (Base);
      Limit : constant R.U128 := B * 2**64;
      M     : R.U128 := Index;
      Next  : R.U128;
   begin
      Num := 0;
      Den := 1;
      Fits := True;
      while M > 0 loop
         if Den > R.U128'Last / B then
            Fits := False;
            return;
         end if;
         Next := Den * B;
         if Next > Limit then
            Fits := False;
            return;
         end if;
         Num := Num * B + M mod B;
         M := M / B;
         Den := Next;
      end loop;
   end Radical_Inverse_Wide;

   function Leaped_Halton_Point
     (N : U64; Leap : U64; Dim : Natural) return Point
   is
      Index    : constant R.U128 := R.U128 (N) * R.U128 (Leap);
      Num, Den : R.U128;
      Fits     : Boolean;
   begin
      if Dim_Failure (Dim, Max_Dimension) then
         return Fail_Point ("out", Out_Text);
      end if;
      if Leap = 0 then
         return Fail_Point ("leap", "must be at least 1");
      end if;
      for J in 1 .. Dim loop
         Radical_Inverse_Wide
           (Index, U32 (T.Nth_Prime (J - 1).Value), Num, Den, Fits);
         if not Fits then
            return Fail_Point ("n", "n * leap is too large");
         end if;
      end loop;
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
            Radical_Inverse_Wide
              (Index, U32 (T.Nth_Prime (J - 1).Value), Num, Den, Fits);
            Result.Values (J) := R.Truncate_Ratio (Num, Den);
         end loop;
      end return;
   end Leaped_Halton_Point;

   type Table is array (U64 range 0 .. 255) of U64;

   --  The Fisher-Yates permutation of the digits of one position.
   function Permutation (Base : U32; Seed, Position : U64) return Table is
      Result : Table := [for K in Table'Range => K];
      S      : constant U64 := Hash.Mix64 (Seed xor Hash.Mix64 (Position));
      Pick   : U64;
      Keep   : U64;
   begin
      for Step in reverse 1 .. U64 (Base) - 1 loop
         Pick :=
           U64
             ((R.U128 (Hash.Mix64 (S xor Step)) * R.U128 (Step + 1)) / 2**64);
         Keep := Result (Step);
         Result (Step) := Result (Pick);
         Result (Pick) := Keep;
      end loop;
      return Result;
   end Permutation;

   function Permuted_Radical_Inverse
     (N : U64; Base : U32; Seed : U64) return Scalar
   is
      B     : constant U64 := U64 (Base);
      Index : U64 := N;
      Num   : R.U128 := 0;
      Den   : R.U128 := 1;
      Pos   : U64 := 0;
   begin
      if not Is_Base (Base, 251) then
         return Fail_Scalar ("base", "must be one of the first 54 primes");
      end if;
      while Den < 2**64 loop
         declare
            Perm : constant Table := Permutation (Base, Seed, Pos);
         begin
            Num := Num * R.U128 (B) + R.U128 (Perm (Index mod B));
         end;
         Den := Den * R.U128 (B);
         Index := Index / B;
         Pos := Pos + 1;
      end loop;
      return Ok_Scalar (R.Truncate_Ratio (Num, Den));
   end Permuted_Radical_Inverse;

   function Permuted_Halton_Point
     (N : U64; Seed : U64; Dim : Natural) return Point is
   begin
      if Dim_Failure (Dim, 54) then
         return Fail_Point ("out", Out_Text);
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
            Result.Values (J) :=
              Permuted_Radical_Inverse
                (N,
                 U32 (T.Nth_Prime (J - 1).Value),
                 Hash.Dimension_Seed (Seed, U64 (J - 1)))
                .Value;
         end loop;
      end return;
   end Permuted_Halton_Point;

end Ricemath_Qmc.Generic_Permuted;
