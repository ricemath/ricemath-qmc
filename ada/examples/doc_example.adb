with Ada.Characters.Latin_1;
with Interfaces;
with Ricemath_Qmc;
with Ricemath_Qmc.Generic_Halton;
with Ricemath_Qmc.Generic_Lattice;

package body Doc_Example is
   package Halton is new Ricemath_Qmc.Generic_Halton (Long_Float);
   package Lattice is new Ricemath_Qmc.Generic_Lattice (Long_Float);

   function Run return String is
      NL : constant String := (1 => Ada.Characters.Latin_1.LF);
      Text : String (1 .. 4096);
      Last : Natural := 0;

      procedure Put_Line (S : String) is
      begin
         Text (Last + 1 .. Last + S'Length + 1) := S & NL;
         Last := Last + S'Length + 1;
      end Put_Line;

      H : constant Halton.Point := Halton.Halton_Point (5, 2);
      G : constant Lattice.U64_Array := [1, 5];
      L : constant Lattice.Point := Lattice.Lattice_Point (3, 8, G, 2);
      Bad : constant Halton.Point := Halton.Halton_Point (5, 0);
   begin
      if H.OK then
         Put_Line ("halton 5: " & Long_Float'Image (H.Values (1)) & " " & Long_Float'Image (H.Values (2)));
      end if;
      if L.OK then
         Put_Line ("lattice 3 of 8: " & Long_Float'Image (L.Values (1)) & " " & Long_Float'Image (L.Values (2)));
      end if;
      if not Bad.OK then
         Put_Line ("error: " & Ricemath_Qmc.Message (Bad.Err));
      end if;
      return Text (1 .. Last);
   end Run;
end Doc_Example;
