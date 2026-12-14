Resolve the tools/gate.sh merge conflict while preserving both branches' checks.
Read the repository plan and provenance before inspecting the conflicting changes.
Validate the shell and focused checks, then run the complete gate to investigate its timeout.
Leave the resolved files on disk for the launcher; do not write git metadata.
The current head already contains a marker-free gate merge retaining fresh Perl fixture replay and standalone CPAN validation; investigating the reported timeout with direct test output.
