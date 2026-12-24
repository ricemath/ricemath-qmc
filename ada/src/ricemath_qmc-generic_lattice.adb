with Ricemath_Qmc.Generic_Float_Helpers;

package body Ricemath_Qmc.Generic_Lattice
  with SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   use type Interfaces.Unsigned_64;

   package H is new Ricemath_Qmc.Generic_Float_Helpers (Real);

   type U128 is mod 2**128;

   function Fail (Name, Reason : String) return Point
   is (OK            => False,
       Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Dim           => 0,
       Err           => Invalid_Input_Error (Name, Reason));

   function Mismatch (Name : String; Expected, Got : Natural) return Point
   is (OK            => False,
       Kind          => Length_Mismatch,
       Name_Length   => Name'Length,
       Reason_Length => 0,
       Dim           => 0,
       Err           => Length_Mismatch_Error (Name, Expected, Got));

   function Check
     (N_Points : U64; Generator : U64_Array; Dim : Natural) return Point is
   begin
      if N_Points = 0 then
         return Fail ("n_points", "must be at least 1");
      elsif Dim = 0 then
         return Fail ("out", "the length (the dimension) must be at least 1");
      elsif Generator'Length /= Dim then
         return Mismatch ("generator", Dim, Generator'Length);
      end if;
      return
        (OK            => True,
         Kind          => Invalid_Input,
         Name_Length   => 0,
         Reason_Length => 0,
         Dim           => Dim,
         Values        => [others => 0.0]);
   end Check;

   function Truncate_Ratio (Num, Den : U128) return Real is
      --  The largest Real not above Num / Den (Num < Den), by long division.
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

   function Residue (N, N_Points, G : U64) return U128
   is (U128 (N mod N_Points) * U128 (G mod N_Points) mod U128 (N_Points));

   function Lattice_Point
     (N, N_Points : U64; Generator : U64_Array; Dim : Natural) return Point
   is
      Checked : constant Point := Check (N_Points, Generator, Dim);
      Result  : Point := Checked;
   begin
      if Checked.OK then
         for J in 1 .. Dim loop
            Result.Values (J) :=
              Truncate_Ratio
                (Residue (N, N_Points, Generator (Generator'First + J - 1)),
                 U128 (N_Points));
         end loop;
      end if;
      return Result;
   end Lattice_Point;

   function Korobov_Generator
     (A, N_Points : U64; Length : Natural) return Integers
   is
      Value : U128;
   begin
      if N_Points = 0 then
         return
           (OK            => False,
            Kind          => Invalid_Input,
            Name_Length   => 8,
            Reason_Length => 18,
            Len           => 0,
            Err           =>
              Invalid_Input_Error ("n_points", "must be at least 1"));
      end if;
      Value := 1 mod U128 (N_Points);
      return
         Result : Integers :=
           (OK            => True,
            Kind          => Invalid_Input,
            Name_Length   => 0,
            Reason_Length => 0,
            Len           => Length,
            Values        => [others => 0])
      do
         for J in 1 .. Length loop
            Result.Values (J) := U64 (Value);
            Value := Value * U128 (A) mod U128 (N_Points);
         end loop;
      end return;
   end Korobov_Generator;

   function Shifted_Numerator
     (R : U128; Shift : Real; N_Points : U64) return U128
   is
      --  floor (shift * 2**64) is exact: the scaling by a power of two is.
      D : constant U128 :=
        U128 (U64 (Long_Float'Floor (H.To_F64 (Shift) * 2.0**64)));
      M : constant U128 := U128 (N_Points) * 2**64;
      A : constant U128 := R * 2**64;
      B : constant U128 := D * U128 (N_Points);
   begin
      return (if A < M - B then A + B else A - (M - B));
   end Shifted_Numerator;

   function Shifted_Lattice_Point
     (N, N_Points : U64;
      Generator   : U64_Array;
      Shift       : Real_Array;
      Dim         : Natural) return Point
   is
      Checked : constant Point := Check (N_Points, Generator, Dim);
      Result  : Point := Checked;
   begin
      if not Checked.OK then
         return Checked;
      elsif Shift'Length /= Dim then
         return Mismatch ("shift", Dim, Shift'Length);
      end if;
      for S of Shift loop
         if not H.Is_Finite (S) or else S < 0.0 or else S >= 1.0 then
            return Fail ("shift", "must be finite and in [0, 1)");
         end if;
      end loop;
      for J in 1 .. Dim loop
         Result.Values (J) :=
           Truncate_Ratio
             (Shifted_Numerator
                (Residue (N, N_Points, Generator (Generator'First + J - 1)),
                 Shift (Shift'First + J - 1),
                 N_Points),
              U128 (N_Points) * 2**64);
      end loop;
      return Result;
   end Shifted_Lattice_Point;

   function Embedded_Check
     (M_Max : U32; Generator : U64_Array; Dim : Natural) return Point is
   begin
      if M_Max not in 1 .. 63 then
         return Fail ("m_max", "must be in 1..=63");
      end if;
      return Check (U64 (2)**Natural (M_Max), Generator, Dim);
   end Embedded_Check;

   function Reversed (I : U64; M_Max : U32) return U64 is
      Rest   : U64 := I;
      Result : U64 := 0;
   begin
      for Bit in 1 .. Natural (M_Max) loop
         Result := Result * 2 + (Rest mod 2);
         Rest := Rest / 2;
      end loop;
      return Result;
   end Reversed;

   function Embedded_Lattice_Point
     (I : U64; M_Max : U32; Generator : U64_Array; Dim : Natural)
      return Point
   is
      Checked : constant Point := Embedded_Check (M_Max, Generator, Dim);
      Result  : Point := Checked;
      Shift   : constant Natural :=
        (if M_Max in 1 .. 63 then Natural (M_Max) else 1);
      Modulus : constant U64 := U64 (2)**Shift;
      K       : constant U64 := Reversed (I, U32 (Shift));
   begin
      if Checked.OK then
         for J in 1 .. Dim loop
            Result.Values (J) :=
              Truncate_Ratio
                (Residue (K, Modulus, Generator (Generator'First + J - 1)),
                 U128 (Modulus));
         end loop;
      end if;
      return Result;
   end Embedded_Lattice_Point;

   function Embedded_Lattice_Point_U64
     (I : U64; M_Max : U32; Generator : U64_Array; Dim : Natural)
      return Integers
   is
      Checked : constant Point := Embedded_Check (M_Max, Generator, Dim);
      Shift   : constant Natural :=
        (if M_Max in 1 .. 63 then Natural (M_Max) else 1);
      Modulus : constant U64 := U64 (2)**Shift;
      K       : constant U64 := Reversed (I, U32 (Shift));
   begin
      if not Checked.OK then
         return
           (OK            => False,
            Kind          => Checked.Kind,
            Name_Length   => Checked.Name_Length,
            Reason_Length => Checked.Reason_Length,
            Len           => 0,
            Err           => Checked.Err);
      end if;
      return
         Result : Integers :=
           (OK            => True,
            Kind          => Invalid_Input,
            Name_Length   => 0,
            Reason_Length => 0,
            Len           => Dim,
            Values        => [others => 0])
      do
         for J in 1 .. Dim loop
            Result.Values (J) :=
              U64
                (Residue (K, Modulus, Generator (Generator'First + J - 1)));
         end loop;
      end return;
   end Embedded_Lattice_Point_U64;

   function Criterion_Q (R, N : U64) return Real is
      Square : constant U64 := N * N;
      Term   : constant U64 := 6 * R * (N - R);
   begin
      if Square >= Term then
         return H.From_U64 (Square - Term) / H.From_U64 (Square);
      else
         return -(H.From_U64 (Term - Square) / H.From_U64 (Square));
      end if;
   end Criterion_Q;

   function Lattice_Criterion
     (N_Points : U64; Generator : U64_Array; Weights : Real_Array)
      return Scalar
   is
      function Failed (Name, Reason : String) return Scalar
      is (OK            => False,
          Kind          => Invalid_Input,
          Name_Length   => Name'Length,
          Reason_Length => Reason'Length,
          Err           => Invalid_Input_Error (Name, Reason));
      Sum, Product : Real := 0.0;
   begin
      if N_Points not in 2 .. 2**20 then
         return Failed ("n_points", "must be in 2..=2^20");
      elsif Generator'Length = 0 or else Generator'Length > Max_Dimension then
         return Failed ("generator", "dimension must be in 1..=MAX_DIMENSION");
      elsif Generator'Length /= Weights'Length then
         return
           (OK            => False,
            Kind          => Length_Mismatch,
            Name_Length   => 7,
            Reason_Length => 0,
            Err           =>
              Length_Mismatch_Error
                ("weights", Generator'Length, Weights'Length));
      end if;
      for W of Weights loop
         if not H.Is_Finite (W) or else W < 0.0 then
            return Failed ("weights", "must be finite and nonnegative");
         end if;
      end loop;
      for K in U64'(0) .. N_Points - 1 loop
         Product := 1.0;
         for J in 0 .. Generator'Length - 1 loop
            Product :=
              Product
              * (1.0
                 + Weights (Weights'First + J)
                   * Criterion_Q
                       (U64
                          (Residue
                             (K, N_Points, Generator (Generator'First + J))),
                        N_Points));
         end loop;
         Sum := Sum + Product;
      end loop;
      return
        (OK            => True,
         Kind          => Invalid_Input,
         Name_Length   => 0,
         Reason_Length => 0,
         Value         => Sum / H.From_U64 (N_Points) - 1.0);
   end Lattice_Criterion;

end Ricemath_Qmc.Generic_Lattice;
