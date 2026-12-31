//! Quasi-Monte Carlo point sets and discrepancies, for `f32` and `f64`.
//!
//! The point functions compute each coordinate as an exact fraction of integers and convert
//! it to the float type by truncation (the largest value of the type that is not above the
//! exact value). So every coordinate is in `[0, 1)`, and every result is fixed bit for bit
//! by its definition in `PLAN.md`, on every platform. A point is written into a caller
//! slice `out`, whose length is the dimension. The functions are generic over the sealed
//! trait [`Float`].
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The function modules are [`batch`], [`discrepancy`], [`discrepancy_periodic`],
//! [`halton`], [`hash`], [`lattice`], [`owen`], [`owen_sobol`], [`permuted`], [`radical`]
//! and [`sobol`]. Every public function of these modules is also re-exported at the crate
//! root, so `ricemath_qmc::halton_point` and `ricemath_qmc::halton::halton_point` are the
//! same function. The module [`sobol_table`] holds the reusable table
//! [`sobol_table::SobolTable`] of the `sobol_*_with` functions.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing, has no
//! dependency. Unsafe SIMD kernels require the optional `simd` feature.
//!
//! ```
//! use ricemath_qmc::{halton_point, van_der_corput};
//! assert_eq!(van_der_corput::<f64>(1), 0.5);
//! let mut p = [0.0_f64; 3];
//! halton_point(5, &mut p).unwrap();
//! assert_eq!(p[0], 0.625); // 5 = 101 in base 2: 0.101 = 5/8
//! assert!(p.iter().all(|&x| (0.0..1.0).contains(&x)));
//! ```
//!
//! Each function of the other modules is at the crate root too:
//!
//! ```
//! use ricemath_qmc::{
//!     centered_discrepancy_squared, halton_points, hammersley_point, korobov_generator,
//!     l2_star_discrepancy_squared, lattice_point, leaped_halton_point,
//!     mixture_discrepancy_squared, owen_scramble_u64, owen_sobol_point, owen_van_der_corput,
//!     scrambled_halton_point, scrambled_radical_inverse, shifted_lattice_point, sobol_point,
//!     sobol_point_u64, sobol_point_u64_with, sobol_point_with, sobol_points_with,
//!     wrap_around_discrepancy_squared,
//! };
//! use ricemath_qmc::sobol_table::SobolTable;
//! let mut p = [0.0_f64; 2];
//! let mut g = [0_u64; 2];
//! scrambled_radical_inverse::<f64>(1, 3, 7).unwrap();
//! scrambled_halton_point(1, 7, &mut p).unwrap();
//! leaped_halton_point(1, 3, &mut p).unwrap();
//! korobov_generator(3, 8, &mut g).unwrap();
//! lattice_point(1, 8, &g, &mut p).unwrap();
//! shifted_lattice_point(1, 8, &g, &[0.5, 0.25], &mut p).unwrap();
//! let _ = owen_scramble_u64(1, 7);
//! let _ = owen_van_der_corput::<f64>(1, 7);
//! sobol_point_u64(1, &mut g).unwrap();
//! sobol_point(1, &mut p).unwrap();
//! let table = SobolTable::<2>::new(2).unwrap();
//! sobol_point_u64_with(&table, 1, &mut g).unwrap();
//! sobol_point_with(&table, 1, &mut p).unwrap();
//! sobol_points_with(&table, 1, 1, &mut p).unwrap();
//! owen_sobol_point(1, 7, &mut p).unwrap();
//! halton_points(0, 1, &mut p).unwrap();
//! hammersley_point(1, 8, &mut p).unwrap();
//! for discrepancy in [
//!     l2_star_discrepancy_squared::<f64>,
//!     centered_discrepancy_squared::<f64>,
//!     wrap_around_discrepancy_squared::<f64>,
//!     mixture_discrepancy_squared::<f64>,
//! ] {
//!     assert!(discrepancy(&p, 2).unwrap().is_finite());
//! }
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

#[rustfmt::skip]
#[cfg(feature = "simd")]
#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), expect(unsafe_code, reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"))]
mod simd;

mod error;
mod exact;
mod float;
mod number;
// The generated tables (tools/oracle/gen_fixtures.py; held by tests/fixtures/MANIFEST) are
// not formatted by rustfmt: the generator writes them.
#[path = "generated/primes.rs"]
#[rustfmt::skip]
mod primes;

pub mod batch;
pub mod discrepancy;
pub mod discrepancy_periodic;
pub mod halton;
pub mod hash;
pub mod lattice;
pub mod owen;
pub mod owen_sobol;
pub mod permuted;
pub mod radical;
pub mod sobol;
pub mod sobol_table;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of every public function.
pub use batch::{
    BatchError, batch_kernel, centered_discrepancy_squared_batch, halton_points, hammersley_point,
    l2_star_discrepancy_squared_batch, mixture_discrepancy_squared_batch,
    wrap_around_discrepancy_squared_batch,
};
pub use discrepancy::{
    centered_discrepancy_squared, centered_discrepancy_squared_ratio, l2_star_discrepancy_squared,
    l2_star_discrepancy_squared_ratio, symmetric_discrepancy_squared_ratio,
    unanchored_discrepancy_squared_ratio, weighted_centered_discrepancy_squared_ratio,
    weighted_l2_star_discrepancy_squared_ratio,
};
pub use discrepancy_periodic::{
    mixture_discrepancy_squared, mixture_discrepancy_squared_ratio,
    wrap_around_discrepancy_squared, wrap_around_discrepancy_squared_ratio,
};
pub use halton::{MAX_DIMENSION, halton_point, nth_prime};
pub use hash::{dimension_seed, mix64};
pub use lattice::{
    korobov_generator, lattice_criterion_ratio, lattice_point, shifted_lattice_point,
};
pub use owen::{owen_scramble_u64, owen_van_der_corput};
pub use owen_sobol::owen_sobol_point;
pub use permuted::{leaped_halton_point, scrambled_halton_point, scrambled_radical_inverse};
pub use radical::{radical_inverse, radical_inverse_exact, unit_from_u64, van_der_corput};
pub use sobol::{
    sobol_point, sobol_point_u64, sobol_point_u64_with, sobol_point_with, sobol_points_with,
};

/// The crate version, from `Cargo.toml`. It is a text string, so no numeric range applies.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
