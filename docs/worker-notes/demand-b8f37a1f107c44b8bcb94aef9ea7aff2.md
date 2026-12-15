I will resolve the docs/matlab.md merge conflict while preserving both branches' documentation intent.
I will inspect the repository plan and provenance before editing and keep changes within the task scope.
I will run focused documentation checks and tools/gate.sh, investigate any failure, and leave git writes to the launcher.
The checkout already contains the resolved MATLAB page: its only difference from the base is the Rust-only batch API note; no conflict markers or unmerged entries remain. I will verify the resolution and reproduce the reported gate timeout without weakening checks.
Focused checks passed: check_pages.py self-test and repository validation, plus Octave test_docs (exit 0). An initial checker invocation used a nonexistent filename; reran with the gate's actual check_pages.py. The full gate is running and has passed prerequisites, specs, documentation, formatting, and Rust clippy.
