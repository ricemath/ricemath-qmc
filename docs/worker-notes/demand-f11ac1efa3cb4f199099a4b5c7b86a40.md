I will add the CPAN release workflow and the requested install guidance.
I will inspect existing Perl packaging tests, docs, and CI conventions first.
I will keep the workflow testable offline and ensure manual runs cannot publish.
I will run the Perl focused checks and project gate before finishing.
Inspected the CPAN package, current workflow pins, gate steps, and docs test constraints.
I will add exact workflow assertions to the existing dist test and then update install text.
The dist regression test now passes. The docs test needs a built C library in this offline checkout; its first run stopped before exercising the documentation example.
Next I will run the project gate, which builds the library and runs the Perl suite in the intended order.
- 2026-12-15T00:20:26Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:21:27Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
The full gate is still running workspace tests with no reported errors so far.
I will let the gate continue to the Perl and remaining platform checks.
- 2026-12-15T00:22:58Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:24:29Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
The rerun passed the README link check and the complete workspace test phase, including doctests and the validation report.
The gate has moved to the no_std and language binding checks, then it will reach Perl validation.
- 2026-12-15T00:26:00Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:27:01Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:28:02Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
Go static checks passed. The gate is still running the Go race tests and benchmark step.
The Perl section follows the Go work; no workflow test or gate error has appeared since the README fix.
- 2026-12-15T00:30:03Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:31:04Z launcher: no commit for 60 s; 880 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
Go race tests, one-shot benchmarks, cross-builds, and the isolated Go module check passed.
The gate has started its binding examples and packaging checks; I will continue through the Perl section.
- 2026-12-15T00:33:05Z launcher: no commit for 60 s; 1001 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:34:06Z launcher: no commit for 60 s; 1062 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:35:07Z launcher: no commit for 60 s; 1122 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:36:07Z launcher: no commit for 60 s; 1183 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
Perl regression assertions now pass syntax, tidy, critic, and prove after the earlier gate rejection.
The gate rerun is progressing through the cached workspace checks; I will confirm the Perl tarball test and final status.
- 2026-12-15T00:39:40Z launcher: no commit for 60 s; 1395 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
The corrected Perl file clears perlcritic and perltidy; the refreshed gate has passed Rust, no_std, docs, C, and is repeating the remaining Go and binding steps.
Once it reaches Perl, I will confirm both the source tests and unpacked distribution check.
- 2026-12-15T00:41:10Z launcher: no commit for 60 s; 1485 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:42:10Z launcher: no commit for 60 s; 1546 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:43:11Z launcher: no commit for 60 s; 1607 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:44:12Z launcher: no commit for 60 s; 1667 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
The repository-only branch now keeps the workflow assertions out of the CPAN archive; the repository workflow, docs, and distribution tests all pass.
I am restarting the declared gate so the standalone tarball path and remaining platform checks verify the final state.
- 2026-12-15T00:46:44Z launcher: no commit for 60 s; 1819 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:47:44Z launcher: no commit for 60 s; 1880 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
Final full-gate run has passed Rust, no_std, documentation, and C checks again.
The Go race-test section is running; the later Perl archive path was separately fixed and its focused package tests pass.
- 2026-12-15T00:49:46Z launcher: no commit for 60 s; 2002 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:50:47Z launcher: no commit for 60 s; 2062 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:51:48Z launcher: no commit for 60 s; 2123 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
- 2026-12-15T00:52:48Z launcher: no commit for 60 s; 2183 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-f11ac1efa3cb4f199099a4b5c7b86a40.md, perl/t/00-dist.t.
Final focused checks pass: repository Perl workflow/docs/dist tests; Perl syntax, tidy, and critic; copied no-git package distribution test.
The final full gate run stopped at the standalone archive when Test2 rejected its skip call. That call is removed, and the copied archive-style test now passes.
The full gate must be rerun after this final archive-test adjustment to confirm GATE GREEN.
