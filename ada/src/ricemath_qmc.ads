--  Ricemath_Qmc: quasi-Monte Carlo library, Ada port of the Rust crate.
--  Errors are values, not exceptions.

package Ricemath_Qmc
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   Max_Dimension : constant := 1000;
   --  Largest dimension of a point (MAX_DIMENSION in the Rust crate).

   type Error_Kind is (Invalid_Input, Length_Mismatch);
   --  One kind for each variant of the Rust Error enum.

   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Name : String (1 .. Name_Length);
      case Kind is
         when Invalid_Input =>
            Reason : String (1 .. Reason_Length);

         when Length_Mismatch =>
            Expected : Natural;
            Got      : Natural;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
   is (Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Name          => Name,
       Reason        => Reason)
   with Pre => Name'First = 1 and then Reason'First = 1;

   function Length_Mismatch_Error
     (Name : String; Expected, Got : Natural) return Error
   is (Kind          => Length_Mismatch,
       Name_Length   => Name'Length,
       Reason_Length => 0,
       Name          => Name,
       Expected      => Expected,
       Got           => Got)
   with Pre => Name'First = 1;

   function Image (Value : Natural) return String
   with Post => Image'Result'First = 1 and then Image'Result'Length >= 1;
   --  Decimal text of a number, with no leading space.

   function Message (E : Error) return String;
   --  The Rust Display text of the error.

   generic
      type Real is digits <>;
   package Generic_Constants with
       SPARK_Mode => Off  --  Real is a generic float type
   is
      Max_Dimension_Real : constant Real := Real (Max_Dimension);
   end Generic_Constants;
   --  The public constants of the crate as values of the float type Real.

end Ricemath_Qmc;
