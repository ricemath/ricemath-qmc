// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes package `pyrmathqmc`, grouped by the core module.
//!
//! Each function has the name, the parameter names and the parameter order of `_TABLE` in
//! `python/pyrmathqmc/_functions.py`. An output buffer is a length parameter, as in the ctypes layer.
//! A slice input goes through the buffer protocol (or a sequence). Each core call runs without the
//! GIL. An error has the class and the status number (kind and C argument position) that the C
//! library gives for the same call (`capi/src/lib.rs`).

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ricemath_qmc::Error;
use ricemath_qmc::{
    discrepancy as disc, discrepancy_periodic as periodic, halton, hash, lattice, owen, owen_sobol,
    permuted, radical, sobol, sobol_table,
};

use crate::to_py_err;

/// A value or a core result of a value, as in `capi/src/lib.rs`.
trait IntoResult<V> {
    fn into_result(self) -> Result<V, Error>;
}
impl<V> IntoResult<V> for Result<V, Error> {
    fn into_result(self) -> Result<V, Error> {
        self
    }
}
macro_rules! plain_result {
    ($($t:ty),*) => { $(impl IntoResult<$t> for $t {
        fn into_result(self) -> Result<$t, Error> { Ok(self) }
    })* };
}
plain_result!(f64, f32, u64, u32);

/// Run `f` without the GIL; map a core error with the C argument names `inputs`.
fn call<V: Send>(
    py: Python<'_>,
    inputs: &[&str],
    f: impl FnOnce() -> Result<V, Error> + Send,
) -> PyResult<V> {
    match py.detach(f) {
        Ok(value) => Ok(value),
        Err(e) => Err(to_py_err(py, &e, inputs)?),
    }
}

/// An element that can also be read from native-endian bytes (a `bytes` buffer).
trait Item: Element + Copy + Default + Send + Sync + for<'a, 'py> FromPyObject<'a, 'py> {
    const SIZE: usize;
    fn from_bytes(chunk: &[u8]) -> Option<Self>;
}
macro_rules! item {
    ($($t:ty),*) => { $(impl Item for $t {
        const SIZE: usize = size_of::<$t>();
        fn from_bytes(chunk: &[u8]) -> Option<Self> {
            Some(<$t>::from_ne_bytes(chunk.try_into().ok()?))
        }
    })* };
}
item!(f64, f32, u64);

/// Read a slice input: a typed buffer, a byte buffer of native-endian items, or a sequence.
fn slice<T: Item>(arg: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    let py = arg.py();
    if let Ok(buffer) = PyBuffer::<T>::get(arg) {
        return buffer.to_vec(py);
    }
    if let Ok(buffer) = PyBuffer::<u8>::get(arg) {
        let bytes = buffer.to_vec(py)?;
        if bytes.len() % T::SIZE != 0 {
            return Err(PyValueError::new_err(
                "the buffer length is not a multiple of the item size",
            ));
        }
        return bytes
            .chunks_exact(T::SIZE)
            .map(|c| T::from_bytes(c).ok_or_else(|| PyValueError::new_err("bad item")))
            .collect();
    }
    arg.extract::<Vec<T>>()
}

/// A scalar function: `inputs` are the arguments, then `out`.
macro_rules! scalar {
    ($name:ident, $t:ty, $core:expr, ($($arg:ident: $ty:ty),*)) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: $ty),*) -> PyResult<$t> {
            call(py, &[$(stringify!($arg),)* "out"], move || {
                IntoResult::<$t>::into_result($core($($arg),*))
            })
        }
    };
}

/// A point function: the arguments, then the output length `out`.
macro_rules! point {
    ($name:ident, $t:ty, $core:expr, ($($arg:ident: $ty:ty),*)) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: $ty,)* out: usize) -> PyResult<Vec<$t>> {
            let mut buffer = vec![<$t>::default(); out];
            call(py, &[$(stringify!($arg),)* "out", "out_len"], move || {
                $core($($arg,)* &mut buffer).map(|()| buffer)
            })
        }
    };
}

/// A discrepancy of points, `dim` coordinates each.
macro_rules! discrepancy {
    ($name:ident, $t:ty, $core:expr) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, points: &Bound<'_, PyAny>, dim: usize) -> PyResult<$t> {
            let points = slice::<$t>(points)?;
            call(py, &["points", "points_len", "dim", "out"], move || {
                $core(&points, dim)
            })
        }
    };
}

/// A weighted discrepancy.
macro_rules! weighted {
    ($name:ident, $t:ty, $core:expr) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(
            py: Python<'_>,
            points: &Bound<'_, PyAny>,
            dim: usize,
            weights: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            let points = slice::<$t>(points)?;
            let weights = slice::<$t>(weights)?;
            let inputs = [
                "points",
                "points_len",
                "dim",
                "weights",
                "weights_len",
                "out",
            ];
            call(py, &inputs, move || $core(&points, dim, &weights))
        }
    };
}

/// A star discrepancy with a work buffer of length `work`.
macro_rules! star {
    ($name:ident, $t:ty, $core:expr) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, points: &Bound<'_, PyAny>, work: usize) -> PyResult<$t> {
            let points = slice::<$t>(points)?;
            let mut buffer = vec![<$t>::default(); work];
            let inputs = ["points", "points_len", "work", "work_len", "out"];
            call(py, &inputs, move || $core(&points, &mut buffer))
        }
    };
}

// radical
scalar!(radical_inverse, f64, radical::radical_inverse::<f64>, (n: u64, base: u32));
scalar!(radical_inverse_f32, f32, radical::radical_inverse::<f32>, (n: u64, base: u32));
scalar!(van_der_corput, f64, radical::van_der_corput::<f64>, (n: u64));
scalar!(van_der_corput_f32, f32, radical::van_der_corput::<f32>, (n: u64));
scalar!(unit_from_u64, f64, radical::unit_from_u64::<f64>, (x: u64));
scalar!(unit_from_u64_f32, f32, radical::unit_from_u64::<f32>, (x: u64));

/// Call core `radical_inverse_exact`: the fraction (numerator, denominator).
#[pyfunction]
fn radical_inverse_exact(py: Python<'_>, n: u64, base: u32) -> PyResult<(u128, u128)> {
    call(py, &["n", "base", "out"], move || {
        radical::radical_inverse_exact(n, base)
    })
}

// halton
scalar!(nth_prime, u32, halton::nth_prime, (j: usize));
point!(halton_point, f64, halton::halton_point, (n: u64));
point!(halton_point_f32, f32, halton::halton_point, (n: u64));

// hash
scalar!(mix64, u64, hash::mix64, (x: u64));
scalar!(dimension_seed, u64, hash::dimension_seed, (seed: u64, j: usize));

// owen
scalar!(owen_van_der_corput, f64, owen::owen_van_der_corput::<f64>, (n: u64, seed: u64));
scalar!(owen_van_der_corput_f32, f32, owen::owen_van_der_corput::<f32>, (n: u64, seed: u64));
scalar!(owen_scramble_u64, u64, owen::owen_scramble_u64, (x: u64, seed: u64));

// permuted
scalar!(scrambled_radical_inverse, f64, permuted::scrambled_radical_inverse::<f64>, (n: u64, base: u32, seed: u64));
scalar!(scrambled_radical_inverse_f32, f32, permuted::scrambled_radical_inverse::<f32>, (n: u64, base: u32, seed: u64));
point!(scrambled_halton_point, f64, permuted::scrambled_halton_point, (n: u64, seed: u64));
point!(scrambled_halton_point_f32, f32, permuted::scrambled_halton_point, (n: u64, seed: u64));
point!(leaped_halton_point, f64, permuted::leaped_halton_point, (n: u64, leap: u64));
point!(leaped_halton_point_f32, f32, permuted::leaped_halton_point, (n: u64, leap: u64));
scalar!(permuted_radical_inverse, f64, permuted::permuted_radical_inverse::<f64>, (n: u64, base: u32, seed: u64));
scalar!(permuted_radical_inverse_f32, f32, permuted::permuted_radical_inverse::<f32>, (n: u64, base: u32, seed: u64));
point!(permuted_halton_point, f64, permuted::permuted_halton_point, (n: u64, seed: u64));
point!(permuted_halton_point_f32, f32, permuted::permuted_halton_point, (n: u64, seed: u64));

// owen_sobol
point!(owen_sobol_point, f64, owen_sobol::owen_sobol_point, (n: u64, seed: u64));
point!(owen_sobol_point_f32, f32, owen_sobol::owen_sobol_point, (n: u64, seed: u64));
point!(digital_shift_sobol_point, f64, owen_sobol::digital_shift_sobol_point, (n: u64, seed: u64));
point!(digital_shift_sobol_point_f32, f32, owen_sobol::digital_shift_sobol_point, (n: u64, seed: u64));
point!(lms_sobol_point_u64, u64, owen_sobol::lms_sobol_point_u64, (n: u64, seed: u64));
point!(lms_sobol_point, f64, owen_sobol::lms_sobol_point, (n: u64, seed: u64));
point!(lms_sobol_point_f32, f32, owen_sobol::lms_sobol_point, (n: u64, seed: u64));

// sobol
point!(sobol_point_u64, u64, sobol::sobol_point_u64, (n: u64));
point!(sobol_point, f64, sobol::sobol_point, (n: u64));
point!(sobol_point_f32, f32, sobol::sobol_point, (n: u64));
point!(interlaced_sobol_point_u64, u64, sobol::interlaced_sobol_point_u64, (n: u64, alpha: u32));
point!(interlaced_sobol_point, f64, sobol::interlaced_sobol_point, (n: u64, alpha: u32));
point!(interlaced_sobol_point_f32, f32, sobol::interlaced_sobol_point, (n: u64, alpha: u32));

// sobol_table
/// A Sobol table of at most 64 dimensions, made by `sobol_table_init`.
#[pyclass(frozen, module = "pyrmathqmc._native_pyo3")]
#[derive(Debug)]
pub(crate) struct SobolTable(Box<sobol_table::SobolTable<64>>);

/// Call core `SobolTable::new`; raise `QmcError` on a failure.
#[pyfunction]
fn sobol_table_init(py: Python<'_>, dim: usize) -> PyResult<SobolTable> {
    call(py, &["dim", "out"], move || {
        sobol_table::SobolTable::<64>::new(dim).map(|t| SobolTable(Box::new(t)))
    })
}

/// A point function that reads a Sobol table.
macro_rules! table_point {
    ($name:ident, $t:ty, $core:expr, ($($arg:ident: $ty:ty),*)) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, table: &Bound<'_, SobolTable>, $($arg: $ty,)* out: usize) -> PyResult<Vec<$t>> {
            let table = &*table.get().0;
            let mut buffer = vec![<$t>::default(); out];
            call(py, &["table", $(stringify!($arg),)* "out", "out_len"], move || {
                $core(table, $($arg,)* &mut buffer).map(|()| buffer)
            })
        }
    };
}
table_point!(sobol_point_u64_with, u64, sobol::sobol_point_u64_with, (n: u64));
table_point!(sobol_point_with, f64, sobol::sobol_point_with, (n: u64));
table_point!(sobol_point_with_f32, f32, sobol::sobol_point_with, (n: u64));
table_point!(sobol_points_with, f64, sobol::sobol_points_with, (start: u64, count: usize));
table_point!(sobol_points_with_f32, f32, sobol::sobol_points_with, (start: u64, count: usize));

// discrepancy
weighted!(
    weighted_l2_star_discrepancy_squared,
    f64,
    disc::weighted_l2_star_discrepancy_squared
);
weighted!(
    weighted_l2_star_discrepancy_squared_f32,
    f32,
    disc::weighted_l2_star_discrepancy_squared
);
weighted!(
    weighted_centered_discrepancy_squared,
    f64,
    disc::weighted_centered_discrepancy_squared
);
weighted!(
    weighted_centered_discrepancy_squared_f32,
    f32,
    disc::weighted_centered_discrepancy_squared
);
discrepancy!(
    symmetric_discrepancy_squared,
    f64,
    disc::symmetric_discrepancy_squared
);
discrepancy!(
    symmetric_discrepancy_squared_f32,
    f32,
    disc::symmetric_discrepancy_squared
);
discrepancy!(
    unanchored_discrepancy_squared,
    f64,
    disc::unanchored_discrepancy_squared
);
discrepancy!(
    unanchored_discrepancy_squared_f32,
    f32,
    disc::unanchored_discrepancy_squared
);
discrepancy!(
    l2_star_discrepancy_squared,
    f64,
    disc::l2_star_discrepancy_squared
);
discrepancy!(
    l2_star_discrepancy_squared_f32,
    f32,
    disc::l2_star_discrepancy_squared
);
discrepancy!(
    centered_discrepancy_squared,
    f64,
    disc::centered_discrepancy_squared
);
discrepancy!(
    centered_discrepancy_squared_f32,
    f32,
    disc::centered_discrepancy_squared
);
star!(star_discrepancy_1d, f64, disc::star_discrepancy_1d);
star!(star_discrepancy_1d_f32, f32, disc::star_discrepancy_1d);
star!(star_discrepancy_2d, f64, disc::star_discrepancy_2d);
star!(star_discrepancy_2d_f32, f32, disc::star_discrepancy_2d);

// discrepancy_periodic
discrepancy!(
    wrap_around_discrepancy_squared,
    f64,
    periodic::wrap_around_discrepancy_squared
);
discrepancy!(
    wrap_around_discrepancy_squared_f32,
    f32,
    periodic::wrap_around_discrepancy_squared
);
discrepancy!(
    mixture_discrepancy_squared,
    f64,
    periodic::mixture_discrepancy_squared
);
discrepancy!(
    mixture_discrepancy_squared_f32,
    f32,
    periodic::mixture_discrepancy_squared
);

// lattice
/// A lattice point function: n, `n_points`, generator, then the output length `out`.
macro_rules! lattice_point {
    ($name:ident, $t:ty) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(
            py: Python<'_>,
            n: u64,
            n_points: u64,
            generator: &Bound<'_, PyAny>,
            out: usize,
        ) -> PyResult<Vec<$t>> {
            let generator = slice::<u64>(generator)?;
            let mut buffer = vec![<$t>::default(); out];
            let inputs = [
                "n",
                "n_points",
                "generator",
                "generator_len",
                "out",
                "out_len",
            ];
            call(py, &inputs, move || {
                lattice::lattice_point(n, n_points, &generator, &mut buffer).map(|()| buffer)
            })
        }
    };
}
lattice_point!(lattice_point, f64);
lattice_point!(lattice_point_f32, f32);
point!(korobov_generator, u64, lattice::korobov_generator, (a: u64, n_points: u64));

/// A shifted lattice point function.
macro_rules! shifted_lattice_point {
    ($name:ident, $t:ty) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(
            py: Python<'_>,
            n: u64,
            n_points: u64,
            generator: &Bound<'_, PyAny>,
            shift: &Bound<'_, PyAny>,
            out: usize,
        ) -> PyResult<Vec<$t>> {
            let generator = slice::<u64>(generator)?;
            let shift = slice::<$t>(shift)?;
            let mut buffer = vec![<$t>::default(); out];
            let inputs = [
                "n",
                "n_points",
                "generator",
                "generator_len",
                "shift",
                "shift_len",
                "out",
                "out_len",
            ];
            call(py, &inputs, move || {
                lattice::shifted_lattice_point(n, n_points, &generator, &shift, &mut buffer)
                    .map(|()| buffer)
            })
        }
    };
}
shifted_lattice_point!(shifted_lattice_point, f64);
shifted_lattice_point!(shifted_lattice_point_f32, f32);

/// The CBC generator function: returns `CbcGenerator(generator, criterion)`.
macro_rules! cbc {
    ($name:ident, $t:ty) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name<'py>(
            py: Python<'py>,
            n_points: u64,
            weights: &Bound<'py, PyAny>,
            out: usize,
            work: usize,
        ) -> PyResult<Bound<'py, PyAny>> {
            let weights = slice::<$t>(weights)?;
            let mut generator = vec![0_u64; out];
            let mut buffer = vec![<$t>::default(); work];
            let inputs = [
                "n_points",
                "weights",
                "weights_len",
                "out",
                "out_len",
                "work",
                "work_len",
                "criterion",
            ];
            let (generator, criterion) = call(py, &inputs, move || {
                lattice::cbc_generator(n_points, &weights, &mut generator, &mut buffer)
                    .map(|c| (generator, c))
            })?;
            py.import("pyrmathqmc._native_pyo3")?
                .getattr("CbcGenerator")?
                .call1((generator, criterion))
        }
    };
}
cbc!(cbc_generator, f64);
cbc!(cbc_generator_f32, f32);

/// The lattice criterion function.
macro_rules! criterion {
    ($name:ident, $t:ty) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(
            py: Python<'_>,
            n_points: u64,
            generator: &Bound<'_, PyAny>,
            weights: &Bound<'_, PyAny>,
        ) -> PyResult<$t> {
            let generator = slice::<u64>(generator)?;
            let weights = slice::<$t>(weights)?;
            let inputs = [
                "n_points",
                "generator",
                "generator_len",
                "weights",
                "weights_len",
                "out",
            ];
            call(py, &inputs, move || {
                lattice::lattice_criterion(n_points, &generator, &weights)
            })
        }
    };
}
criterion!(lattice_criterion, f64);
criterion!(lattice_criterion_f32, f32);

/// An embedded lattice point function.
macro_rules! embedded {
    ($name:ident, $t:ty, $core:expr) => {
        #[doc = concat!("Call core `", stringify!($name), "`; raise `QmcError` on a failure.")]
        #[pyfunction]
        fn $name(
            py: Python<'_>,
            i: u64,
            m_max: u32,
            generator: &Bound<'_, PyAny>,
            out: usize,
        ) -> PyResult<Vec<$t>> {
            let generator = slice::<u64>(generator)?;
            let mut buffer = vec![<$t>::default(); out];
            let inputs = ["i", "m_max", "generator", "generator_len", "out", "out_len"];
            call(py, &inputs, move || {
                $core(i, m_max, &generator, &mut buffer).map(|()| buffer)
            })
        }
    };
}
embedded!(embedded_lattice_point, f64, lattice::embedded_lattice_point);
embedded!(
    embedded_lattice_point_f32,
    f32,
    lattice::embedded_lattice_point
);
embedded!(
    embedded_lattice_point_u64,
    u64,
    lattice::embedded_lattice_point_u64
);

/// Add the class `SobolTable` and the functions of radical to `sobol`.
fn register_points(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<SobolTable>()?;
    m.add_function(wrap_pyfunction!(radical_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(radical_inverse_f32, m)?)?;
    m.add_function(wrap_pyfunction!(van_der_corput, m)?)?;
    m.add_function(wrap_pyfunction!(van_der_corput_f32, m)?)?;
    m.add_function(wrap_pyfunction!(unit_from_u64, m)?)?;
    m.add_function(wrap_pyfunction!(unit_from_u64_f32, m)?)?;
    m.add_function(wrap_pyfunction!(radical_inverse_exact, m)?)?;
    m.add_function(wrap_pyfunction!(nth_prime, m)?)?;
    m.add_function(wrap_pyfunction!(halton_point, m)?)?;
    m.add_function(wrap_pyfunction!(halton_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(mix64, m)?)?;
    m.add_function(wrap_pyfunction!(dimension_seed, m)?)?;
    m.add_function(wrap_pyfunction!(owen_van_der_corput, m)?)?;
    m.add_function(wrap_pyfunction!(owen_van_der_corput_f32, m)?)?;
    m.add_function(wrap_pyfunction!(owen_scramble_u64, m)?)?;
    m.add_function(wrap_pyfunction!(scrambled_radical_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(scrambled_radical_inverse_f32, m)?)?;
    m.add_function(wrap_pyfunction!(scrambled_halton_point, m)?)?;
    m.add_function(wrap_pyfunction!(scrambled_halton_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(leaped_halton_point, m)?)?;
    m.add_function(wrap_pyfunction!(leaped_halton_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(permuted_radical_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(permuted_radical_inverse_f32, m)?)?;
    m.add_function(wrap_pyfunction!(permuted_halton_point, m)?)?;
    m.add_function(wrap_pyfunction!(permuted_halton_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(owen_sobol_point, m)?)?;
    m.add_function(wrap_pyfunction!(owen_sobol_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(digital_shift_sobol_point, m)?)?;
    m.add_function(wrap_pyfunction!(digital_shift_sobol_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(lms_sobol_point_u64, m)?)?;
    m.add_function(wrap_pyfunction!(lms_sobol_point, m)?)?;
    m.add_function(wrap_pyfunction!(lms_sobol_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_point_u64, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_point, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(interlaced_sobol_point_u64, m)?)?;
    m.add_function(wrap_pyfunction!(interlaced_sobol_point, m)?)?;
    m.add_function(wrap_pyfunction!(interlaced_sobol_point_f32, m)?)?;
    Ok(())
}

/// Add the functions of `sobol_table` to lattice.
fn register_rest(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sobol_table_init, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_point_u64_with, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_point_with, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_point_with_f32, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_points_with, m)?)?;
    m.add_function(wrap_pyfunction!(sobol_points_with_f32, m)?)?;
    m.add_function(wrap_pyfunction!(weighted_l2_star_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(
        weighted_l2_star_discrepancy_squared_f32,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(weighted_centered_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(
        weighted_centered_discrepancy_squared_f32,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(symmetric_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(symmetric_discrepancy_squared_f32, m)?)?;
    m.add_function(wrap_pyfunction!(unanchored_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(unanchored_discrepancy_squared_f32, m)?)?;
    m.add_function(wrap_pyfunction!(l2_star_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(l2_star_discrepancy_squared_f32, m)?)?;
    m.add_function(wrap_pyfunction!(centered_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(centered_discrepancy_squared_f32, m)?)?;
    m.add_function(wrap_pyfunction!(star_discrepancy_1d, m)?)?;
    m.add_function(wrap_pyfunction!(star_discrepancy_1d_f32, m)?)?;
    m.add_function(wrap_pyfunction!(star_discrepancy_2d, m)?)?;
    m.add_function(wrap_pyfunction!(star_discrepancy_2d_f32, m)?)?;
    m.add_function(wrap_pyfunction!(wrap_around_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(wrap_around_discrepancy_squared_f32, m)?)?;
    m.add_function(wrap_pyfunction!(mixture_discrepancy_squared, m)?)?;
    m.add_function(wrap_pyfunction!(mixture_discrepancy_squared_f32, m)?)?;
    m.add_function(wrap_pyfunction!(lattice_point, m)?)?;
    m.add_function(wrap_pyfunction!(lattice_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(korobov_generator, m)?)?;
    m.add_function(wrap_pyfunction!(shifted_lattice_point, m)?)?;
    m.add_function(wrap_pyfunction!(shifted_lattice_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(cbc_generator, m)?)?;
    m.add_function(wrap_pyfunction!(cbc_generator_f32, m)?)?;
    m.add_function(wrap_pyfunction!(lattice_criterion, m)?)?;
    m.add_function(wrap_pyfunction!(lattice_criterion_f32, m)?)?;
    m.add_function(wrap_pyfunction!(embedded_lattice_point, m)?)?;
    m.add_function(wrap_pyfunction!(embedded_lattice_point_f32, m)?)?;
    m.add_function(wrap_pyfunction!(embedded_lattice_point_u64, m)?)?;
    Ok(())
}

/// Add the functions and the class `SobolTable` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register_points(m)?;
    register_rest(m)
}
