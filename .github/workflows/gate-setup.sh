#!/usr/bin/env bash
# Install prerequisites before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$HOME/perl5/bin:$HOME/go/bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
# Ubuntu 24.04 supplies the C/C++ compilers, clang-tidy, cppcheck and shell tools.
# Fail here if the image no longer supplies one of them.
for tool in bash git nice awk basename cmp cp diff dirname find grep mkdir mktemp rm sort tar \
  cc c++ gcc g++ clang-tidy cppcheck perl cpan podchecker prove make; do
  command -v "$tool" >/dev/null || { echo "setup: missing image tool $tool" >&2; exit 1; }
done
sudo apt-get update
sudo apt-get install -y gnat gprbuild libaunit22-dev alire gcc-aarch64-linux-gnu libc6-dev-arm64-cross qemu-user gfortran gnucobol3
# fpm: fixed release of the Fortran package manager (single static binary).
mkdir -p "$HOME/.local/bin"
curl -fsSL -o "$HOME/.local/bin/fpm" https://github.com/fortran-lang/fpm/releases/download/v0.10.1/fpm-0.10.1-linux-x86_64
chmod +x "$HOME/.local/bin/fpm"
sudo alr -n install --prefix="$HOME/.local" gnatformat gnatcheck gnatprove
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user ruff==0.17.6 maturin==1.16.0 pytest==9.0.2 \
  setuptools==78.1.1 wheel==0.46.3
# Use the core CPAN client to install a fixed cpanm release without a bootstrap download script.
PERL_MM_USE_DEFAULT=1 PERL_MM_OPT="INSTALL_BASE=$HOME/perl5" \
  cpan -T MIYAGAWA/App-cpanminus-1.7048.tar.gz
cpanm --local-lib "$HOME/perl5" --notest \
  FFI::Platypus@2.12 Test2::Suite@0.000162 Perl::Critic@1.156 Perl::Tidy@20260826
# Check the imports that syntax checks need, before any build starts.
perl -MFFI::Platypus::Record -MFFI::Platypus::Buffer -MTest2::V0 -MPerl::Critic -MPerl::Tidy -e1
python3 -c 'import venv, pytest, setuptools, wheel'
export GOBIN="$HOME/.local/bin"
mkdir -p "$GOBIN"
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Each lockfile owns its manifest, including workspaces outside the root workspace.
git ls-files -z -- Cargo.lock '**/Cargo.lock' | while IFS= read -r -d '' lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done
