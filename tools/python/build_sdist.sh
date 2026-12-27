#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 ]]; then
  echo "usage: build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
python_dir="$repo_root/python"
out_folder=$(mkdir -p "$1" && cd "$1" && pwd)
restore_dir=$(mktemp -d "${TMPDIR:-/tmp}/qmc-sdist-licences.XXXXXX")
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
moved=()

restore_licences() {
  local name
  for name in "${moved[@]}"; do
    if [[ -e "$restore_dir/$name" ]]; then
      mv "$restore_dir/$name" "$python_dir/$name"
    fi
  done
  rmdir "$restore_dir"
}
trap restore_licences EXIT

for name in "${licences[@]}"; do
  if [[ -e "$python_dir/$name" ]]; then
    mv "$python_dir/$name" "$restore_dir/$name"
    moved+=("$name")
  fi
done

cd "$python_dir"
"${MATURIN:-maturin}" sdist --out "$out_folder"
