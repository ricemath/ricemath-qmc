//! Quasi-Monte Carlo point sets and discrepancies, for `f32` and `f64`.
//!
//! The point functions compute each coordinate as an exact fraction of integers and convert
//! it to the float type by truncation (the largest value of the type that is not above the
//! exact value). So every coordinate is in `[0, 1)`, and every result is fixed bit for bit
//! by its definition in `PLAN.md`, on every platform. A point is written into a caller
//! slice `out`, whose length is the dimension. The functions are generic over the sealed
//! trait [`Float`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`hash`], [`radical`] and [`halton`] are written. Each other function
//! module holds the description of the functions that a row writes; functions are called by
//! their module path, for example `ricemath_qmc::halton::halton_point`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing, has no
//! dependency and no unsafe code.
//!
//! ```
//! use ricemath_qmc::{halton_point, van_der_corput};
//! assert_eq!(van_der_corput::<f64>(1), 0.5);
//! let mut p = [0.0_f64; 3];
//! halton_point(5, &mut p).unwrap();
//! assert_eq!(p[0], 0.625); // 5 = 101 in base 2: 0.101 = 5/8
//! assert!(p.iter().all(|&x| (0.0..1.0).contains(&x)));
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod exact;
mod float;
// The generated tables (tools/oracle/gen_fixtures.py; held by tests/fixtures/MANIFEST) are
// not formatted by rustfmt: the generator writes them.
#[path = "generated/primes.rs"]
#[rustfmt::skip]
mod primes;
// The table of the Sobol coordinates; the row `SOBOL-OWN-DIRECTION-NUMBERS` uses it.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
#[path = "generated/sobol.rs"]
#[rustfmt::skip]
mod sobol_table;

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

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use halton::{MAX_DIMENSION, halton_point, nth_prime};
pub use hash::{dimension_seed, mix64};
pub use radical::{radical_inverse, radical_inverse_exact, unit_from_u64, van_der_corput};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
