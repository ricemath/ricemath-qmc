# pyrmathqmc

Quasi-Monte Carlo sampling for Python: Halton, Hammersley and Sobol sequences, rank-1 lattice rules, Owen
scrambling and squared L2 discrepancies, in f64 and f32. The package calls the C library of the Rust crate
`ricemath-qmc` through ctypes; each platform wheel holds that library in `pyrmathqmc/_lib/`.

```sh
pip install pyrmathqmc
```

For more, read the [install guide](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-notes.md).

```python
import pyrmathqmc
```

The package has no runtime dependency. Documentation:
<https://github.com/ricemath/ricemath-qmc-rust/blob/main/docs/python.md>.

Licence: `MIT OR Apache-2.0`.
