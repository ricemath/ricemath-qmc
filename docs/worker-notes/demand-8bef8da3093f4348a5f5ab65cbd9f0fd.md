Fix the reported Pyright attribute error in tools/check_assistant.py.
Preserve the checker behavior and the supplied validation rules.
Run focused Python typing, lint, assistant and package checks; leave the full gate to the factory.
CodeGraph reports an empty checkout index; used direct source inspection without creating an index.
The failure is the namedtuple _asdict access on object; preserve the runtime check and retrieve the method dynamically.
Reproduced the Pyright failure before editing. A direct getattr fix triggered Ruff B009; replaced it with an explicit dynamic type cast after hasattr.
The assistant gate fragment passed: 43 functions, 43 questions, examples, resource equality, Ruff lint and format. Nested record and scalar conversion checks also passed.
Final: Pyright reports 0 errors and 0 warnings. All focused assistant checks pass; installed-wheel and full-gate verification remain with the factory. The checker fix is complete.
