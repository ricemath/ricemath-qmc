//! Scalar lane kernels; each chunk has at most 64 lanes.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
    scalar: fn(&[T], usize) -> Result<T, Error>,
    method: u8,
) -> Result<(), BatchError> {
    let _ = method;
    for (name, got) in [("dims", dims.len()), ("out", out.len())] {
        if got != points.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: points.len(),
                got,
            });
        }
    }
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if crate::simd::run(points, dims, out, method) {
        return Ok(());
    }
    for ((points, dims), out) in points
        .chunks(64)
        .zip(dims.chunks(64))
        .zip(out.chunks_mut(64))
    {
        for ((points, &dim), result) in points.iter().zip(dims).zip(out) {
            *result = scalar(points, dim);
        }
    }
    Ok(())
}
