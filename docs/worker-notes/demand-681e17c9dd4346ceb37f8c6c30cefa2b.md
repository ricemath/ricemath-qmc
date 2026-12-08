Plan: fix the post-check findings (RUF100, FURB173, complexity) in python/tests/test_readme.py.
Why: the other work of the task is already at the head. Run the test with cwd=python, so no env code is needed.
