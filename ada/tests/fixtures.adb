with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Fixed;

package body Fixtures is

   function Fail_Text (File : String; Line : Natural; Why : String) return String
   is (File & ":" & Ada.Strings.Fixed.Trim (Natural'Image (Line), Ada.Strings.Left)
       & ": " & Why);

   function Count_Fields (Line : String) return Positive is
      Count : Positive := 1;
   begin
      for C of Line loop
         if C = ASCII.HT then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Count_Fields;

   function Field (Row : String; Index : Positive) return String is
      First : Positive := Row'First;
      Seen  : Positive := 1;
   begin
      for I in Row'Range loop
         if Row (I) = ASCII.HT then
            if Seen = Index then
               return Row (First .. I - 1);
            end if;
            Seen := Seen + 1;
            First := I + 1;
         end if;
      end loop;
      if Seen = Index then
         return Row (First .. Row'Last);
      end if;
      raise Fixture_Error with "no field " & Natural'Image (Index);
   end Field;

   function Column (T : Table; Name : String) return Positive is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Fixture_Error with T.Name (1 .. T.Name_Length) & ": no column " & Name;
   end Column;

   function From_Bits (Bits : Interfaces.Unsigned_64) return Long_Float is
      function Convert is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      return Convert (Bits);
   end From_Bits;

   function Bit_Equal (Got, Want : Long_Float) return Boolean is
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
   begin
      return Bits (Got) = Bits (Want);
   end Bit_Equal;

   function Num (Text : String) return Long_Float is
   begin
      if Text = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Text = "inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Text = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end Num;

   function Read
     (File_Name : String; Directory : String := "tests/fixtures/")
      return Table
   is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Width  : Natural := 0;
      Marker : constant String := " rows";
   begin
      Result.Name_Length := File_Name'Length;
      Result.Name (1 .. File_Name'Length) := File_Name;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Directory & File_Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Integer := Raw'Last - Boolean'Pos
              (Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR);
            Line : constant String := Raw (Raw'First .. Last);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               --  Header line 2 ends with "; N rows".
               if Line'Length > Marker'Length
                 and then Line (Line'Last - 4 .. Line'Last) = Marker
               then
                  declare
                     Start : Natural := Line'Last - 5;
                  begin
                     while Line (Start) in '0' .. '9' loop
                        Start := Start - 1;
                     end loop;
                     Result.Header_Rows := Natural'Value (Line (Start + 1 .. Line'Last - 5));
                  end;
               end if;
            elsif Width = 0 then
               Width := Count_Fields (Line);
               for I in 1 .. Width loop
                  Result.Columns.Append (Field (Line, I));
               end loop;
            else
               if Count_Fields (Line) /= Width then
                  Ada.Text_IO.Close (File);
                  raise Fixture_Error with Fail_Text (File_Name, Number, "bad row");
               end if;
               Result.Rows.Append (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Width = 0 then
         raise Fixture_Error with Fail_Text (File_Name, Number, "no column line");
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Has_Column (T : Table; Name : String) return Boolean is
   begin
      for C of T.Columns loop
         if C = Name then
            return True;
         end if;
      end loop;
      return False;
   end Has_Column;

   function Check_Value
     (T : Table; Row : String; Got, Reversed, Eps : Long_Float;
      Has_X : out Boolean) return Boolean
   is
      O : constant Long_Float := Num (Field (Row, Column (T, "o")));
      X : constant String := Field (Row, Column (T, "x"));
      Discrepancy : constant Boolean := Has_Column (T, "scale");
      Limit : Long_Float := 0.0;
      OK : Boolean;
   begin
      Has_X := X /= "-";
      if Discrepancy then
         Limit := Num (Field (Row, Column (T, "k"))) *
           (Eps * Num (Field (Row, Column (T, "scale"))));
         OK := Within (abs (Got - O), Limit) and then
           Within (abs (Got - Reversed), 2.0 * Limit);
      else
         OK := Bit_Equal (Got, O) and then Got >= 0.0 and then Got < 1.0;
         if Num (Field (Row, Column (T, "ulps"))) /= 0.0 then
            raise Fixture_Error with "unsupported nonzero ulps";
         end if;
      end if;
      if Has_X then
         declare
            Ref : constant Long_Float := Num (X);
            X_Limit : constant Long_Float :=
              (if Discrepancy then Limit + abs (Ref - O) else 2.0 * Eps);
         begin
            OK := OK and then Within (abs (Got - Ref), X_Limit);
         end;
      end if;
      return OK;
   end Check_Value;

   procedure Replay
     (T : Table; Function_Name : String; Eps : Long_Float;
      Evaluate : not null access procedure
        (Row : String; Reverse_Order : Boolean; Value : out Long_Float;
         Code : out Ada.Strings.Unbounded.Unbounded_String);
      Counts : out Report)
   is
      use Ada.Strings.Unbounded;
      Failures : Unbounded_String;
      Index : Natural := 0;
      Got, Reversed : Long_Float;
      Code, Reverse_Code : Unbounded_String;
      OK, Has_X : Boolean;
      Discrepancy : constant Boolean := Has_Column (T, "scale");
   begin
      Counts := (others => 0);
      for Row of T.Rows loop
         Index := Index + 1;
         if Field (Row, Column (T, "function")) = Function_Name then
            Counts.Rows := Counts.Rows + 1;
            Evaluate (Row, False, Got, Code);
            if not Discrepancy and then Field (Row, Column (T, "error")) /= "-" then
               Counts.Error_Rows := Counts.Error_Rows + 1;
               OK := To_String (Code) = Field (Row, Column (T, "error"));
            elsif Length (Code) /= 0 then
               OK := False;
            else
               Reversed := Got;
               Reverse_Code := Null_Unbounded_String;
               if Discrepancy then
                  Evaluate (Row, True, Reversed, Reverse_Code);
               end if;
               OK := Check_Value (T, Row, Got, Reversed, Eps, Has_X)
                 and then Length (Reverse_Code) = 0;
               if Has_X then
                  Counts.X_Rows := Counts.X_Rows + 1;
               end if;
            end if;
            if not OK then
               Append (Failures, " " & Natural'Image (Index));
            end if;
         end if;
      end loop;
      if Counts.Rows = 0 or else Length (Failures) /= 0 then
         raise Fixture_Error with T.Name (1 .. T.Name_Length) &
           ": failed rows:" & To_String (Failures) & " (" & Function_Name & ")";
      end if;
   end Replay;

end Fixtures;
