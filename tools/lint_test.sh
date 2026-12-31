#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
# Given a clean branch, no language is named; given a new file, only its language is linted;
# given a finding, the script exits 1 and names the language; given a missing tool, it fails.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/repo/tools" "$tmp/bin" "$tmp/home"
cp "$here/lint.sh" "$tmp/repo/tools/lint.sh"
for tool in gnatcheck mh_lint mh_style; do
    printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/$tool"
    chmod +x "$tmp/bin/$tool"
done
check() { # check NAME CONDITION...
    name=$1; shift
    "$@" || { echo "lint_test: FAILED: $name"; exit 1; }
}
cd "$tmp/repo"
export HOME="$tmp/home" GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
git init -q .
git config user.email t@example.org
git config user.name t
mkdir ada matlab
echo 'x' >ada/a.adb
echo 'x' >matlab/m.m
git add -A
git commit -q -m start
git update-ref refs/remotes/origin/main HEAD
run() { PATH="$tmp/bin:/usr/bin:/bin" sh tools/lint.sh "$@" 2>&1; }

out=$(run) || true
check "clean branch names no language" test -z "$out"

echo 'y' >matlab/new.m
out=$(run) || true
check "new file lints its language" test "$out" = "lint: matlab is done"

printf '#!/bin/sh\necho finding\nexit 1\n' >"$tmp/bin/mh_lint"
status=0
out=$(run) || status=$?
check "finding exits 1" test "$status" = 1
check "finding names the language" sh -c 'printf "%s\n" "$1" | grep -q "lint: matlab has findings"' sh "$out"

rm "$tmp/bin/gnatcheck"
status=0
out=$(run ada) || status=$?
check "missing tool fails" test "$status" = 1
check "missing tool names the language" sh -c 'printf "%s\n" "$1" | grep -q "lint: ada has findings"' sh "$out"
echo "lint_test: ok"
