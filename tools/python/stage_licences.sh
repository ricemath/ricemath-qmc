#!/usr/bin/env bash
# Copies the licence files of the repository root into python/ before maturin builds a wheel.
# maturin gives no error for a missing licence-files entry, so this script stops when a root file is missing.
set -euo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)

for name in "${licences[@]}"; do
  if [[ ! -f "$repo_root/$name" ]]; then
    echo "stage_licences.sh: missing $repo_root/$name" >&2
    exit 1
  fi
done

for name in "${licences[@]}"; do
  cp "$repo_root/$name" "$repo_root/python/$name"
done
