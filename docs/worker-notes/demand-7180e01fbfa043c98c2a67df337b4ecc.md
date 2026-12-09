# Notes demand-7180e01f
- Plan: replace macos-13 -> macos-15-intel, macos-14 -> macos-15 in wheels.yml, python tests, docs.
- Add gate check that fails on macos-13/14 in .github/workflows.
- Read AGENTS.md, gate.sh, check_wheels_workflow.py first.
- Edited wheels.yml, docs/python-wheels.md. Next: retired-runner check in gate-prerequisites.mjs + test.
- Added retired-runner check + 4 tests in gate-prerequisites.mjs; running gate.
