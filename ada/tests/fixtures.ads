with Ada.Containers.Indefinite_Vectors;

package Fixtures is
   --  Reader of the files of tests/fixtures/ (.tsv) and the replay rules.

   Fixture_Error : exception;
   --  The message names the file and the line.

   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);

   type Table is record
      Name    : String (1 .. 32) := [others => ' '];
      Name_Length : Natural := 0;
      Columns : Line_Vectors.Vector;
      Rows    : Line_Vectors.Vector;
      Header_Rows : Natural := 0;
      --  Row count that the header line "N rows" states, 0 if none.
   end record;

   function Read
     (File_Name : String; Directory : String := "tests/fixtures/")
      return Table;
   --  Reads tests/fixtures/<File_Name>; comment lines start with '#'.

   function Field (Row : String; Index : Positive) return String;
   --  The Index-th tab separated field of a row (Index starts at 1).

   function Column (T : Table; Name : String) return Positive;

   function Num (Text : String) return Long_Float;
   --  A number field: nan, inf, -inf or decimal text.

   function Within (Err, Bound : Long_Float) return Boolean
   is (Err <= Bound);
   --  False for NaN: the form of every bound check of the replay.

   function Bound (K, Eps, Scale : Long_Float) return Long_Float
   is (K * Eps * Scale);
   --  The tolerance of a discrepancy row: k * eps * scale.

   function Bit_Equal (Got, Want : Long_Float) return Boolean
   is (Got = Want or else (Got /= Got and then Want /= Want));
   --  The rule of a row with ulps 0.
end Fixtures;
