# Contributing

## Behaviour comes from Rust

The Go code is a port. Behaviour comes from the Rust crate and from spec/ in this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The lint rules are in .golangci.yml. Write a lint exception only with the name of the linter and a comment.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-qmc/issues.
