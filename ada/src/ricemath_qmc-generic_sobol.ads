with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Sobol with
    SPARK_Mode => Off  --  float result on a generic float type
is
   --  Port of src/sobol.rs: Sobol points in base 2 with the direction
   --  numbers of this crate (not those of Joe and Kuo). Index N is in the
   --  natural order, not the Gray-code order. Coordinate 0 is the van der
   --  Corput sequence. The Rust array output is a result value here, and
   --  the table of Sobol_Table is a value with a capacity discriminant.

   subtype U64 is Interfaces.Unsigned_64;
   type Real_Array is array (Positive range <>) of Real;
   type U64_Array is array (Positive range <>) of U64;

   type Point
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural;
      Dim                        : Natural)
   is record
      case OK is
         when True =>
            Values : Real_Array (1 .. Dim);

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   type Fixed_Point
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural;
      Dim                        : Natural)
   is record
      case OK is
         when True =>
            Values : U64_Array (1 .. Dim);

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   type Direction_Row is array (0 .. 63) of U64;
   type Direction_Rows is array (Positive range <>) of Direction_Row;

   type Sobol_Table (Capacity : Natural) is record
      Dim  : Natural := 0;
      --  The active dimension, 1 .. Capacity.
      Rows : Direction_Rows (1 .. Capacity) := [others => [others => 0]];
      --  Cumulative xor of the direction numbers (Gray-code basis).
   end record;

   type Table_Result
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural;
      Capacity                   : Natural)
   is record
      case OK is
         when True =>
            Table : Sobol_Table (Capacity);

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function Sobol_Point_U64 (N : U64; Dim : Natural) return Fixed_Point;
   --  Coordinate j is the xor of the direction numbers of the set bits of
   --  N. Unit: 2**-64 (fixed point), in [0, 1). Error: "out" when Dim is 0
   --  or above Max_Dimension.

   function Sobol_Point (N : U64; Dim : Natural) return Point;
   --  Sobol_Point_U64 cut down to Real. Unit: none, in [0, 1). Error:
   --  "out" as above.

   function Interlaced_Sobol_Point_U64
     (N : U64; Alpha : U64; Dim : Natural) return Fixed_Point;
   --  Output coordinate j interlaces the bits of the Sobol coordinates
   --  j * Alpha .. j * Alpha + Alpha - 1 from the top and keeps 64 bits.
   --  Unit: 2**-64. Errors, in order: "alpha" when Alpha is not 1 to 4;
   --  "out" when Dim is 0 or Dim * Alpha is above Max_Dimension.

   function Interlaced_Sobol_Point
     (N : U64; Alpha : U64; Dim : Natural) return Point;
   --  Interlaced_Sobol_Point_U64 cut down to Real. Unit: none, in [0, 1).
   --  Errors: as above.

   function New_Table (Capacity, Dim : Natural) return Table_Result;
   --  The Gray-code basis of the first Dim coordinates. Error: "dim" when
   --  Dim is 0, above Max_Dimension or above Capacity.

   function Sobol_Point_U64_With
     (Table : Sobol_Table; N : U64; Dim : Natural) return Fixed_Point;
   --  The same point as Sobol_Point_U64 for the first Dim coordinates,
   --  from the table. Unit: 2**-64. Error: "out" when Dim is 0 or above
   --  Table.Dim.

   function Sobol_Point_With
     (Table : Sobol_Table; N : U64; Dim : Natural) return Point;
   --  The same point as Sobol_Point, from the table. Unit: none. Error:
   --  "out" as above.

   function Sobol_Points_With
     (Table : Sobol_Table; Start : U64; Count : Natural) return Point;
   --  The points Start .. Start + Count - 1 in rows of Table.Dim values,
   --  one flat array. Unit: none. Errors, in order: "count" when
   --  Count * Table.Dim does not fit in Natural; "start" when the last
   --  index does not fit in U64. The Rust LengthMismatch error cannot
   --  occur: the result has the right length.

end Ricemath_Qmc.Generic_Sobol;
