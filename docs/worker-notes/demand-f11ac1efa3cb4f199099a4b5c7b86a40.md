I will inspect the existing task changes and the relevant Perl workflow and tests.
The post-check reports a one-line bloat over the 150-line budget.
I will identify removable duplication while retaining the required behavior.
I will run focused checks and the project gate if time permits.
The workflow and task edits are already present in the seeded snapshot; the reported count covers this task's patch, not the current uncommitted diff.
The workflow uses a multiline Python duplicate check and separate archive validation steps; I am reducing repeated shell/Python scaffolding without changing the publish conditions.
