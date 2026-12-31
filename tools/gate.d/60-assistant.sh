step "Assistant metadata: coverage, examples, search questions and package resource"
PYTHONPATH="$PWD/python" RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" \
  python3 tools/check_assistant.py pyrmathqmc --self-test
PYTHONPATH="$PWD/python" RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" \
  python3 tools/check_assistant.py pyrmathqmc
PYTHONPATH="$PWD/python" RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" \
  python3 python/tests/check_assistant_resource.py docs/assistant/functions.json
if [ -x target/wheel-venv/bin/python ]; then
  target/wheel-venv/bin/python -I python/tests/check_assistant_resource.py docs/assistant/functions.json
fi
ruff check --config tools/lint/ruff.toml tools/check_assistant.py python/tests/check_assistant_resource.py
ruff format --check --config tools/lint/ruff.toml tools/check_assistant.py python/tests/check_assistant_resource.py
