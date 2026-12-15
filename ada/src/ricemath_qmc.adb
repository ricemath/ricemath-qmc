package body Ricemath_Qmc
  with SPARK_Mode => Off  --  string building with run-time lengths
is

   function Image (Value : Natural) return String is
      Digits_Text : String (1 .. 10) := (others => '0');
      Rest        : Natural := Value;
      Pos         : Natural := 10;
   begin
      loop
         Digits_Text (Pos) := Character'Val (48 + Rest mod 10);
         Rest := Rest / 10;
         exit when Rest = 0 or else Pos = 1;
         Pos := Pos - 1;
      end loop;
      declare
         Result : constant String (1 .. 11 - Pos) := Digits_Text (Pos .. 10);
      begin
         return Result;
      end;
   end Image;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input   =>
            return "invalid input " & E.Name & ": " & E.Reason;

         when Length_Mismatch =>
            return
              "length of "
              & E.Name
              & " is "
              & Image (E.Got)
              & ", it must be "
              & Image (E.Expected);
      end case;
   end Message;

end Ricemath_Qmc;
