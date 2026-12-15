with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;

package body Doc_Tests with
    SPARK_Mode => Off  --  tests read files and use AUnit
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Read (Name : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Read;

   --  The text of the code block that follows Marker in the page.
   function Block (Page, Marker : String) return String is
      Start : constant Natural := Ada.Strings.Fixed.Index (Page, Marker);
      Open  : Natural;
      Close : Natural;
   begin
      Assert (Start > 0, "marker missing in docs/ada.md: " & Marker);
      Open := Ada.Strings.Fixed.Index (Page, "" & LF, Ada.Strings.Fixed.Index (Page, "```", Start)) + 1;
      Close := Ada.Strings.Fixed.Index (Page, LF & "```", Open);
      return Page (Open .. Close);
   end Block;

   --  Names the first line where A and B differ.
   procedure Assert_Same_Lines (Want, Got, What : String) is
      W : Natural := Want'First;
      G : Natural := Got'First;
      Line_No : Natural := 1;
   begin
      while W <= Want'Last and then G <= Got'Last loop
         declare
            WE : constant Natural := Ada.Strings.Fixed.Index (Want, "" & LF, W);
            GE : constant Natural := Ada.Strings.Fixed.Index (Got, "" & LF, G);
            WL : constant String := Want (W .. (if WE = 0 then Want'Last else WE - 1));
            GL : constant String := Got (G .. (if GE = 0 then Got'Last else GE - 1));
         begin
            Assert (WL = GL, What & " line" & Natural'Image (Line_No)
                    & " differs: document has [" & WL & "], program has [" & GL & "]");
            exit when WE = 0 or else GE = 0;
            W := WE + 1;
            G := GE + 1;
            Line_No := Line_No + 1;
         end;
      end loop;
      Assert (Want = Got, What & " differs in length");
   end Assert_Same_Lines;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page : constant String := Read ("docs/ada.md");
   begin
      Assert_Same_Lines
        (Block (Page, "<!-- example-code -->"),
         Read ("ada/examples/doc_example.adb"), "example code");
      Assert_Same_Lines
        (Block (Page, "<!-- example-output -->"), Doc_Example.Run, "example output");
   end Test_Example;

   procedure Test_Every_Function (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page   : constant String := Read ("docs/ada.md");
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            Spec : constant String := Read (Ada.Directories.Full_Name (Item));
            Pos  : Natural := Spec'First;
         begin
            loop
               Pos := Ada.Strings.Fixed.Index (Spec, LF & "   function ", Pos);
               exit when Pos = 0;
               declare
                  First : constant Natural := Pos + 13;
                  Last  : Natural := First;
               begin
                  while Spec (Last + 1) not in ' ' | LF loop
                     Last := Last + 1;
                  end loop;
                  Assert (Ada.Strings.Fixed.Index (Page, Spec (First .. Last)) > 0,
                          "docs/ada.md does not name " & Spec (First .. Last));
                  Count := Count + 1;
                  Pos := Last;
               end;
            end loop;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count >= 40, "too few functions found");
   end Test_Every_Function;

end Doc_Tests;
