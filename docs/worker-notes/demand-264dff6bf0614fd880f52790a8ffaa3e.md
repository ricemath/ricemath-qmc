I will fix the reported static type errors in the Python fixture replay test.
I will preserve the existing replay behavior and limit code changes to python/tests/test_replay.py.
I will run the focused Python checks and fixture replay, then the declared project gate.
This required work record will capture results and any remaining limitations.
Fixed integer slice bounds, callable annotation, and generator return type; pyright reports zero errors and baseline ruff passes. Python suite and project gate are running; investigating four failures reported by existing Python tests.
