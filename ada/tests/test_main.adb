with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Ricemath_Qmc;

procedure Test_Main is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;

   package Float_Constants is new Ricemath_Qmc.Generic_Constants (Float);
   package Long_Float_Constants is new Ricemath_Qmc.Generic_Constants (Long_Float);
   use AUnit.Assertions;
   use Ricemath_Qmc;

   --  Reads the version line of Cargo.toml (the gate runs at the repository root).
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Ada.Text_IO.Close (File);
               return Ada.Strings.Fixed.Trim (Line (11 .. Line'Last), Ada.Strings.Both)
                 (2 .. Line'Last - 11);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Message (Invalid_Input_Error ("base", "x")) = "invalid input base: x",
              "invalid input text");
      Assert (Message (Length_Mismatch_Error ("generator", 3, 2))
              = "length of generator is 2, it must be 3",
              "length mismatch text");
      Assert (Message (Length_Mismatch_Error ("n", 1000, 0))
              = "length of n is 0, it must be 1000",
              "length mismatch text, zero");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust_Max : constant Natural := Natural'Value ("1000");  --  MAX_DIMENSION in src/halton.rs
   begin
      Assert (Max_Dimension = Rust_Max, "Max_Dimension");
      Assert (Float_Constants.Max_Dimension_Real = Float (Rust_Max), "Float constant");
      Assert (Long_Float_Constants.Max_Dimension_Real = Long_Float (Rust_Max),
              "Long_Float constant");
   end Test_Constants;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Unrestricted_Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Unrestricted_Access, "Constants for both float types");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Qmc");
   end Name;

   type Case_Access is access Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_Access'(new Test_Case));
      return Result;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
