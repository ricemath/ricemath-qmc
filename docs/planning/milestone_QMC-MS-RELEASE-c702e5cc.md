# Milestone QMC-MS-RELEASE-c702e5cc: Release: the next version

- QMC-FIXTURES-2-SVERIF | Qmc: 1 test(s) of tests/sverif.rs fail on 10x denser oracle fixtures; add the failing inputs as rows and fix the code or the stated tolerance | 2da89adcce3eadd1b14091ff5bffb59f2df2618f
- QMC-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | dc395dd71cc626775bb5bc9b805b10b3a236ca22
- QMC-MUTANTS-6-DISCREPANCY-FLOAT-LATTICE-PERMUTED | Qmc tests: kill the 27 mutants that the tests do not catch in src/discrepancy.rs, src/float.rs, src/lattice.rs, src/permuted.rs, src/discrepancy_periodic.rs and src/exact.rs. | 518373362ee4c0acc4bf0f83b254505399d4af99
- QMC-MUTANTS-7-OWEN-SOBOL | Qmc tests: kill the 2 mutants that the tests do not catch in src/owen.rs and src/sobol.rs. | 812496f3034c8bacea5604224c6782c8fe762bfd
- QMC-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-qmc: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | 575dc1a634bd06573a63b77058c2cc131372e195
  - QMC-OWNER-FIX-REMOVE-TRACKED-BUILD-OUTPUT | Owner fix: remove the tracked build output under go/target/ of ricemath-qmc (1777 files) and ignore build folders at every depth | 0cf733c70b3f336e9e4250aec1f8183d2063a1f7
- QMC-PYTHON-PYO3-PYRMQMC | Python pyrmqmc by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - QMC-PYTHON-PYO3-PYRMQMC-1 | pyrmqmc pyo3 (a): new python/pyo3 Cargo package and the exception classes | 7aa8f9f71d82f5bc7f98765f0c296d907dfdcc63
  - QMC-PYTHON-PYO3-PYRMQMC-2 | pyrmqmc pyo3 (b): every public function of the ctypes package in the pyo3 module | 7bc5f8f78f338cf13ed24db669e47315bf6b6193
  - QMC-PYTHON-PYO3-PYRMQMC-3 | pyrmqmc pyo3 (c): module switch, replay through pyo3, maturin wheel, gate wheel step and docs | d6811a3b419b6be28ff3950509d8c85dc02f5a46
  - QMC-PYTHON-WHEEL-PYRMQMC | Python wheel pyrmqmc: the Rust C library inside a platform wheel, import package pyrmqmc, gate step, wheel workflow | 9fcec45ce44f518cec7d45f5d6848659427a9e61
- QMC-SVERIF-4-RECHECK-3 | Qmc SVERIF recheck 3: check the open findings again after the fix rows, write the new grade and the next follow-ups | 90586b689622d42d730d8dedf8c7282400a7777c
  - QMC-SVERIF-FIX-R3-2-BOUNDARY-GRIDS | Run the D3 boundary and special-value grids | 0fece1512e1b13941d4fbe83a4b3a72fd6b2a510
  - QMC-SVERIF-FIX-R3-4-API-AND-CGO-CHECKS | Probe the sealed trait and the cgo extension calls | 328ec66175c630ca79005fa283131d49580ef355
  - QMC-SVERIF-FIX-R3-5-PROCESS-AUDIT | Finish the D6.5 and D7 process audits | 3b779e1bfd5bafb2d02dc5b91247fb484a4066f4
