step "Lint of the languages other than Rust and Python: test of the script, then all languages"
sh tools/lint_test.sh
sh tools/lint.sh --all
