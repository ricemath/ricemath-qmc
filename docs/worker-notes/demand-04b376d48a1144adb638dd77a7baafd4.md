I will inspect the repository plan and the gate prerequisite regression tests.
I will reproduce the package standalone-mode failures and fix their cause within the gate tooling.
I will run the focused regression suite and relevant formatting or static checks; the full gate is excluded by the task.
Reproduced both failures: the stale cargo stub ignored --target-dir and the assertion expected an obsolete summary; updated the stub and added assertions for both standalone feature modes.
The complete prerequisite regression suite is running; JavaScript syntax, workflow validation, and base-relative whitespace checks passed. Production package behavior remains unchanged.
Finished: all 163 gate prerequisite regression tests passed in 13.0 seconds, including both repaired package cases (each under one second); syntax, workflow checks, and diff whitespace checks passed. Full gate deferred to factory as instructed.
