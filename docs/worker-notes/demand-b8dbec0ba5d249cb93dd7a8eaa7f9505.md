Implement the eight requested C exports using existing wrapper macros and error details.
Read the repository plan and source provenance before implementation.
Write failing unit coverage first, then update replay, C smoke coverage and generated declarations.
Run the focused C API tests and the declared project gate; keep all edits in the authorized checkout.
Confirmed all eight core signatures and existing error/pointer macros; integer-only APIs follow the documented single-export convention. Adding unit tests before wrappers.
New unit tests failed on missing exports before implementation, then all three typed groups passed after adding wrappers. Header regenerated without generator changes; adding replay and C smoke coverage next.
