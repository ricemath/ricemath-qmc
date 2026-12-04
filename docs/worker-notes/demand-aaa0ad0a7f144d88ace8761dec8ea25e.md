I will make CI run the repository gate with explicit tool and target prerequisites.
I will add fast Node regression tests for missing prerequisites and workflow pins before changing the gate.
I will preserve repository-file guards, keep changes within the task files, and run the full gate.
Added Node tests first: 20 prerequisite cases failed against the original gate as expected; six pin-check cases passed. Implemented preflight, direct tool execution, CI setup, and supplied action pins; next run focused tests and inspect the diff.
