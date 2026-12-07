//! The error type of every function.
//!
//! Design point Q10 (`PLAN.md`). A function checks its inputs first and computes nothing
//! before the checks pass.

use core::fmt;

/// Why a function gave no value.
///
/// `InvalidInput` reports an input outside its accepted range; `LengthMismatch` reports a
/// slice of the wrong length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: outside its domain (for example a base below 2, a dimension of
    /// 0 or above the maximum, an index whose product with the leap overflows `u64`, or a
    /// point coordinate that is NaN or outside `[0, 1]`).
    InvalidInput {
        /// The name of the input, as the signature writes it (`"base"`, `"out"`, `"n"`,
        /// `"leap"`, `"n_points"`, `"shift"`, `"i"`, `"j"`, `"start"`, `"dim"`, `"points"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// Two slices that must have the same length do not.
    LengthMismatch {
        /// The name of the slice whose length is wrong (for example `"generator"`).
        name: &'static str,
        /// The length that it must have.
        expected: usize,
        /// The length that it has.
        got: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::LengthMismatch {
                name,
                expected,
                got,
            } => write!(f, "length of {name} is {got}, it must be {expected}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks the length of an output slice of a point: 1 to `max` coordinates (name `"out"`).
pub(crate) fn check_out_len(len: usize, max: usize) -> Result<(), Error> {
    if len == 0 || len > max {
        Err(Error::InvalidInput {
            name: "out",
            reason: "the length (the dimension) must be 1 to the maximum dimension",
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_out_len};

    #[test]
    fn out_length_check() {
        assert_eq!(check_out_len(1, 1000), Ok(()));
        assert_eq!(check_out_len(1000, 1000), Ok(()));
        assert!(matches!(
            check_out_len(0, 1000),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(check_out_len(1001, 1000).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "base",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input base: x");
        let e = Error::LengthMismatch {
            name: "generator",
            expected: 3,
            got: 2,
        };
        assert_eq!(e.to_string(), "length of generator is 2, it must be 3");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
