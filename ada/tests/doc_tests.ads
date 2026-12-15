with AUnit.Test_Cases;

package Doc_Tests with
    SPARK_Mode => Off  --  tests read files and use AUnit
is
   --  Checks of docs/ada.md against ada/examples and ada/src.

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  The code and the output of the example equal the document.

   procedure Test_Every_Function (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Each function of the public specifications is named in the document.

end Doc_Tests;
