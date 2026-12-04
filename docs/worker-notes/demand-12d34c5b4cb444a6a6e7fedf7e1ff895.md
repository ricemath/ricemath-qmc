Implement the part 2 Python bindings through the existing ctypes table and factory.
Read the plan, provenance rules, Python package, and C export signatures first.
Add scoped binding and stub changes, then prove return bits and error details in the requested test file.
Run focused Python checks and the project gate; keep generated fixtures unchanged.
The native prototype table already covers part 2; the factory lacks fraction and table output handling. Initial tests cannot collect until the release C library is built; building it now before recording the expected missing-binding failures.
