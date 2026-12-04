I will add C error-detail ABI and value checks to the existing smoke test.
I will preserve existing checks and change only the smoke test plus these required notes.
I will verify the expected/found mutation is detected, restore it, and run the project gate.
The inherited smoke test already covers the requested ABI, values, text padding, and clearing; added output-marker checks after both NULL-detail radical errors without changing existing checks.
Focused C99 smoke passed with 384 checks. Swapping fault_of expected/found made exactly d.expected == 3 and d.found == 2 fail (exit 1); restored capi/src/lib.rs byte for byte. Next: full gate.
The gate passed C lint v1, including the sanitizer smoke execution; workspace tests are building. Diff checks show no retained library-source mutation.
Workspace tests remain in the existing cbc_generator suite; no failure has been reported. Waiting for the required full gate to finish.
