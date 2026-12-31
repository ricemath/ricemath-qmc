I will inspect the current README link convention and the example page checks.
I will identify why the unpacked crate rejects the new examples link.
I will make the smallest change within the task scope and keep the example page intact.
I will run focused documentation and packaged-crate tests, since the full gate is prohibited here.
The package failure comes from the new relative README link; the README test permits only absolute, in-page, MATLAB, and XLL links. I changed the examples link to the repository's existing absolute GitHub format. Next I am running the focused README and examples tests.
Both focused workspace tests pass, including Python output comparison for all three examples. The unpacked package test also passes for the README link rule, which reproduced the reported review failure. I am checking the packaged worked-example guard and final diff state now; the complete gate remains delegated to the factory as instructed.
The unpacked `worked_examples` test passes, and `python3 -I tools/check_pages.py` reports `check_pages: ok`. The README link is now absolute and both example page outputs remain verified. No further source change is needed; I am leaving the full gate to the factory because it exceeds this run's allowed time.
