# QMC-REFACTORY-15-TEST-README-DOCS-TEST

Clear ruff D103 (7), E501 (1), S603 (1) in python/tests/test_readme.py and two gocritic badRegexp plus one govet shadow in go/docs_test.go. Behaviour stays the same. Drop the matching pairs from tools/lint/ruff-baseline.toml. No public API change, no arithmetic reorder, no lint config edit.

Next: read the two files, the ruff baseline, and the lint config, then fix each site in place.
