//! Scalar lane dispatch. Each lane keeps the scalar operation order.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
    scalar: fn(&[T], usize) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (name, got) in [("dims", dims.len()), ("out", out.len())] {
        if got != points.len() {
            return Err(BatchError::LengthMismatch {
                name,
                expected: points.len(),
                got,
            });
        }
    }
    let mut lanes = [Ok(T::ZERO); 64];
    for ((inputs, dimensions), outputs) in points
        .chunks(64)
        .zip(dims.chunks(64))
        .zip(out.chunks_mut(64))
    {
        for ((input, dim), lane) in inputs.iter().zip(dimensions).zip(lanes.iter_mut()) {
            *lane = scalar(input, *dim);
        }
        for (output, lane) in outputs.iter_mut().zip(lanes.iter()) {
            *output = *lane;
        }
    }
    Ok(())
}
