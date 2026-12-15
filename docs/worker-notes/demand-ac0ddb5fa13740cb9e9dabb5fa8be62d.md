Read the repository rules and inspect the scalar batch API from part 1.
Check the benchmark selection before changing SIMD policy or code.
Implement and test AVX2 dispatch only for selected scalar kernels.
Run focused checks and the declared gate if implementation is needed.
Part 1 supplies four discrepancy batch functions; no benchmark no-selection document exists. Implement packed lanes with scalar fallback for mixed or invalid shapes.
