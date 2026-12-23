Read the repository plan and provenance before changing the Java packaging.
Implement bundled native loading, Maven metadata, and the platform publishing workflow within the authorized scope.
Verify failure behavior and jar replay through the offline gate; do not publish or alter the task plan.
Added a loader regression before implementation: a missing bundled platform must name its platform and override property; staged-jar tests now require native/<os>-<arch> paths.
Confirmed the new diagnostic test fails on the original loader. Implemented platform resources and shutdown unloading/cleanup; focused loader checks now pass. Added dependency metadata and installation documentation.
Added a five-platform native build, aggregate Maven jar, per-runner replay, and tag-only Central publishing with secret checks and an existing-version skip. The gate now validates POM metadata and runs replay using jar-contained natives.
