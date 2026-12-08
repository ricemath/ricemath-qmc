# Worker notes: demand-80d4e8ecb6f54c72a48bcc3ca0cb25f0
- Plan: resolve the README.md merge conflict with origin/dev-001, then run the gate.
- Why: the head restructured the README; the base renamed the Python package (to pyrmathqmc) and edited the old sections.
- Done: conflict resolved (kept the head layout, ported the pyrmathqmc rename into 'Other languages > Python'). Next: gate.
- Gate failed on the old name in this note; reworded, rerun. python/tests README test expects the old headings; check it next.
