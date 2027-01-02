step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_wasm_forms.py --check
python3 -I tools/python/gen_number_forms.py --check
# The Python runtime tests need the C library, built by the later binding steps.
