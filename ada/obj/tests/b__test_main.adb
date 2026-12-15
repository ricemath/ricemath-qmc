pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E011 : Short_Integer; pragma Import (Ada, E011, "ada__exceptions_E");
   E015 : Short_Integer; pragma Import (Ada, E015, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E239 : Short_Integer; pragma Import (Ada, E239, "ada__assertions_E");
   E109 : Short_Integer; pragma Import (Ada, E109, "ada__strings__utf_encoding_E");
   E117 : Short_Integer; pragma Import (Ada, E117, "ada__tags_E");
   E107 : Short_Integer; pragma Import (Ada, E107, "ada__strings__text_buffers_E");
   E202 : Short_Integer; pragma Import (Ada, E202, "gnat_E");
   E135 : Short_Integer; pragma Import (Ada, E135, "ada__streams_E");
   E153 : Short_Integer; pragma Import (Ada, E153, "system__file_control_block_E");
   E137 : Short_Integer; pragma Import (Ada, E137, "system__finalization_root_E");
   E133 : Short_Integer; pragma Import (Ada, E133, "ada__finalization_E");
   E152 : Short_Integer; pragma Import (Ada, E152, "system__file_io_E");
   E197 : Short_Integer; pragma Import (Ada, E197, "system__storage_pools_E");
   E195 : Short_Integer; pragma Import (Ada, E195, "system__finalization_masters_E");
   E241 : Short_Integer; pragma Import (Ada, E241, "system__storage_pools__subpools_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "ada__strings__unbounded_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "ada__calendar_E");
   E148 : Short_Integer; pragma Import (Ada, E148, "ada__text_io_E");
   E199 : Short_Integer; pragma Import (Ada, E199, "system__pool_global_E");
   E262 : Short_Integer; pragma Import (Ada, E262, "system__regexp_E");
   E255 : Short_Integer; pragma Import (Ada, E255, "ada__directories_E");
   E155 : Short_Integer; pragma Import (Ada, E155, "aunit_E");
   E157 : Short_Integer; pragma Import (Ada, E157, "aunit__memory_E");
   E164 : Short_Integer; pragma Import (Ada, E164, "aunit__memory__utils_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "ada_containers__aunit_lists_E");
   E193 : Short_Integer; pragma Import (Ada, E193, "aunit__tests_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "aunit__time_measure_E");
   E166 : Short_Integer; pragma Import (Ada, E166, "aunit__test_results_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "aunit__assertions_E");
   E208 : Short_Integer; pragma Import (Ada, E208, "aunit__test_filters_E");
   E210 : Short_Integer; pragma Import (Ada, E210, "aunit__simple_test_cases_E");
   E205 : Short_Integer; pragma Import (Ada, E205, "aunit__reporter_E");
   E215 : Short_Integer; pragma Import (Ada, E215, "aunit__reporter__text_E");
   E224 : Short_Integer; pragma Import (Ada, E224, "aunit__test_cases_E");
   E222 : Short_Integer; pragma Import (Ada, E222, "aunit__test_suites_E");
   E220 : Short_Integer; pragma Import (Ada, E220, "aunit__run_E");
   E228 : Short_Integer; pragma Import (Ada, E228, "fixtures_E");
   E247 : Short_Integer; pragma Import (Ada, E247, "ricemath_qmc_E");
   E251 : Short_Integer; pragma Import (Ada, E251, "ricemath_qmc__generic_float_helpers_E");
   E249 : Short_Integer; pragma Import (Ada, E249, "ricemath_qmc__generic_discrepancy_E");
   E226 : Short_Integer; pragma Import (Ada, E226, "discrepancy_tests_E");
   E288 : Short_Integer; pragma Import (Ada, E288, "ricemath_qmc__generic_discrepancy_periodic_E");
   E270 : Short_Integer; pragma Import (Ada, E270, "ricemath_qmc__generic_lattice_E");
   E276 : Short_Integer; pragma Import (Ada, E276, "lattice_tests_E");
   E268 : Short_Integer; pragma Import (Ada, E268, "ricemath_qmc__generic_radical_E");
   E266 : Short_Integer; pragma Import (Ada, E266, "ricemath_qmc__generic_halton_E");
   E264 : Short_Integer; pragma Import (Ada, E264, "doc_example_E");
   E253 : Short_Integer; pragma Import (Ada, E253, "doc_tests_E");
   E282 : Short_Integer; pragma Import (Ada, E282, "ricemath_qmc__hash_E");
   E286 : Short_Integer; pragma Import (Ada, E286, "periodic_tests_E");
   E280 : Short_Integer; pragma Import (Ada, E280, "ricemath_qmc__generic_owen_E");
   E294 : Short_Integer; pragma Import (Ada, E294, "radical_tests_E");
   E284 : Short_Integer; pragma Import (Ada, E284, "ricemath_qmc__generic_owen_sobol_E");
   E278 : Short_Integer; pragma Import (Ada, E278, "owen_sobol_tests_E");
   E292 : Short_Integer; pragma Import (Ada, E292, "ricemath_qmc__generic_permuted_E");
   E290 : Short_Integer; pragma Import (Ada, E290, "permuted_tests_E");
   E298 : Short_Integer; pragma Import (Ada, E298, "ricemath_qmc__generic_sobol_E");
   E296 : Short_Integer; pragma Import (Ada, E296, "sobol_tests_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E228 := E228 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "fixtures__finalize_spec");
      begin
         F1;
      end;
      E222 := E222 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "aunit__test_suites__finalize_spec");
      begin
         F2;
      end;
      E224 := E224 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "aunit__test_cases__finalize_spec");
      begin
         F3;
      end;
      E215 := E215 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "aunit__reporter__text__finalize_spec");
      begin
         F4;
      end;
      E208 := E208 - 1;
      E210 := E210 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "aunit__simple_test_cases__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__test_filters__finalize_spec");
      begin
         F6;
      end;
      E159 := E159 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__assertions__finalize_spec");
      begin
         F7;
      end;
      E166 := E166 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__test_results__finalize_spec");
      begin
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__tests__finalize_spec");
      begin
         E193 := E193 - 1;
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "ada__directories__finalize_body");
      begin
         E255 := E255 - 1;
         F10;
      end;
      declare
         procedure F11;
         pragma Import (Ada, F11, "ada__directories__finalize_spec");
      begin
         F11;
      end;
      E262 := E262 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "system__regexp__finalize_spec");
      begin
         F12;
      end;
      E199 := E199 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "system__pool_global__finalize_spec");
      begin
         F13;
      end;
      E148 := E148 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "ada__text_io__finalize_spec");
      begin
         F14;
      end;
      E123 := E123 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "ada__strings__unbounded__finalize_spec");
      begin
         F15;
      end;
      E241 := E241 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "system__storage_pools__subpools__finalize_spec");
      begin
         F16;
      end;
      E195 := E195 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "system__finalization_masters__finalize_spec");
      begin
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "system__file_io__finalize_body");
      begin
         E152 := E152 - 1;
         F18;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E024 := E024 + 1;
      Ada.Containers'Elab_Spec;
      E040 := E040 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E068 := E068 + 1;
      Ada.Numerics'Elab_Spec;
      E031 := E031 + 1;
      Ada.Strings'Elab_Spec;
      E055 := E055 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E057 := E057 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E060 := E060 + 1;
      Interfaces.C'Elab_Spec;
      E045 := E045 + 1;
      System.Exceptions'Elab_Spec;
      E025 := E025 + 1;
      System.Object_Reader'Elab_Spec;
      E084 := E084 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E050 := E050 + 1;
      System.Os_Lib'Elab_Body;
      E073 := E073 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E017 := E017 + 1;
      E015 := E015 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E039 := E039 + 1;
      E011 := E011 + 1;
      Ada.Assertions'Elab_Spec;
      E239 := E239 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E109 := E109 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E117 := E117 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E107 := E107 + 1;
      Gnat'Elab_Spec;
      E202 := E202 + 1;
      Ada.Streams'Elab_Spec;
      E135 := E135 + 1;
      System.File_Control_Block'Elab_Spec;
      E153 := E153 + 1;
      System.Finalization_Root'Elab_Spec;
      E137 := E137 + 1;
      Ada.Finalization'Elab_Spec;
      E133 := E133 + 1;
      System.File_Io'Elab_Body;
      E152 := E152 + 1;
      System.Storage_Pools'Elab_Spec;
      E197 := E197 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E195 := E195 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E241 := E241 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E123 := E123 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E170 := E170 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E148 := E148 + 1;
      System.Pool_Global'Elab_Spec;
      E199 := E199 + 1;
      System.Regexp'Elab_Spec;
      E262 := E262 + 1;
      Ada.Directories'Elab_Spec;
      Ada.Directories'Elab_Body;
      E255 := E255 + 1;
      E157 := E157 + 1;
      E155 := E155 + 1;
      E164 := E164 + 1;
      E161 := E161 + 1;
      Aunit.Tests'Elab_Spec;
      E193 := E193 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E168 := E168 + 1;
      Aunit.Test_Results'Elab_Spec;
      E166 := E166 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E159 := E159 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E210 := E210 + 1;
      E208 := E208 + 1;
      Aunit.Reporter'Elab_Spec;
      E205 := E205 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E215 := E215 + 1;
      Aunit.Test_Cases'Elab_Spec;
      E224 := E224 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E222 := E222 + 1;
      E220 := E220 + 1;
      Fixtures'Elab_Spec;
      E228 := E228 + 1;
      E247 := E247 + 1;
      E251 := E251 + 1;
      E249 := E249 + 1;
      E226 := E226 + 1;
      E288 := E288 + 1;
      E270 := E270 + 1;
      E276 := E276 + 1;
      E268 := E268 + 1;
      E266 := E266 + 1;
      Doc_Example'Elab_Body;
      E264 := E264 + 1;
      E253 := E253 + 1;
      E282 := E282 + 1;
      E286 := E286 + 1;
      E280 := E280 + 1;
      Radical_Tests'Elab_Body;
      E294 := E294 + 1;
      E284 := E284 + 1;
      Owen_Sobol_Tests'Elab_Body;
      E278 := E278 + 1;
      E292 := E292 + 1;
      Permuted_Tests'Elab_Body;
      E290 := E290 + 1;
      E298 := E298 + 1;
      Sobol_Tests'Elab_Body;
      E296 := E296 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/fixtures.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_float_helpers.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_discrepancy.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/discrepancy_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_discrepancy_periodic.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_lattice.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/lattice_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_radical.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_halton.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/doc_example.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/doc_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-hash.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/periodic_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_owen.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/radical_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_owen_sobol.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/owen_sobol_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_permuted.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/permuted_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/ricemath_qmc-generic_sobol.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/sobol_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/test_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-133769-722c3e0eeeeb4c04acba8d2ee2dc0305/demand-94d120da7ed64de0aa1882ce79530cbe-20261215-123801/work/ada/obj/lib/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -ldl
--  END Object file/option list   

end ada_main;
