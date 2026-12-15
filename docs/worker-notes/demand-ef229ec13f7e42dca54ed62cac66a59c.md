NEON kernels, gate steps and CHANGELOG entry already exist in the branch.
The merge of part 2 left conflict markers in tools/gate.sh, gate-prerequisites.mjs and gate-setup.sh.
I joined both sides: the aarch64 tools and target plus the Ada tools of part 2.
Next: run the aarch64 clippy and the batch tests under qemu.
