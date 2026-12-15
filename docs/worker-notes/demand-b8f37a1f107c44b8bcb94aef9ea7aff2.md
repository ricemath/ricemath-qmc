Resolve the docs/matlab.md merge conflict within the authorized documentation scope.
Read the project plan and provenance before inspecting both sides of the conflict.
Preserve the batch API documentation and the base branch additions without changing code or fixtures.
Validate the resolved documentation and run the repository gate; leave git writes to the launcher.
Resolved the opening conflict, retaining language navigation and the Rust-only API note while removing the obsolete Status heading. The page check required all five Rust-only names in its existing exclusion format; updated the note accordingly and will rerun validation.
