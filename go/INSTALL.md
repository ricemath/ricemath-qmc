# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package uses the standard library only.

## Install the module

```sh
go get ricemath.com/qmc@latest
```

To use a fixed version, write `@v0.1.1`.

Import it with:

```go
import "ricemath.com/qmc"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/qmc"
)

func main() {
	p := make([]float64, 2)
	_ = qmc.HaltonPoint(0, p)
	fmt.Println(qmc.Version, p)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-qmc
cd ricemath-qmc/go
go test ./...
```

Some tests run only in a clone. They read files outside go/.

## For maintainers

The folder cgo/ holds an optional package that calls the Rust C library. It needs cgo, a C compiler and the build tag `ricemath_capi`.
