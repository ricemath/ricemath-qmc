step "Python number forms: table coverage, dispatch, bounds and plain fixture replay"
PYTHONPATH="$PWD/python" RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" \
  python3 -m pytest -q -p no:cacheprovider python/tests/test_number_forms.py
ruff check --config tools/lint/ruff-baseline.toml \
  tools/python/gen_number_forms.py python/pyrmathqmc/_forms.py python/tests/test_number_forms.py
ruff format --check --config tools/lint/ruff-baseline.toml \
  tools/python/gen_number_forms.py python/pyrmathqmc/_forms.py python/tests/test_number_forms.py
