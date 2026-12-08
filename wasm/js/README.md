# @ricemath/qmc

Quasi-Monte Carlo point sets of the Rust crate ricemath-qmc, compiled to one WebAssembly module
(`qmc.wasm`, packaged next to `qmc.js`). The JavaScript wrapper computes nothing: every value comes
from the module.

```sh
npm install @ricemath/qmc
```

Node 22 or later:

```js
import { load } from "@ricemath/qmc";

// With no argument, load() reads the qmc.wasm file of the package.
const qmc = await load();
console.log(qmc.version);
console.log(qmc.f64.radicalInverse(17n, 3));
// load(bytes) still takes the module bytes or a compiled WebAssembly.Module.
```

In a browser, `load()` fetches `qmc.wasm` from the URL of `qmc.js`.

The full API, the error codes and the precision objects `f64` and `f32` are in
[docs/wasm.md](https://github.com/ricemath/ricemath-qmc-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
