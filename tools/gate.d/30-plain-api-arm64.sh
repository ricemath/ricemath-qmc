step "plain calls: the same bits on ARM64 (tests/plain_api.rs)"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --test plain_api
