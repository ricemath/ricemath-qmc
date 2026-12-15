//! Optional processor kernels. Scalar functions define the results.
#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "aarch64")]
mod aarch64;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        option_env!("RICEMATH_QMC_FORCE_SCALAR").is_none() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        option_env!("RICEMATH_QMC_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    false
}

#[cfg(target_arch = "x86_64")]
pub(crate) fn run<T: crate::Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, crate::Error>],
    method: u8,
) -> bool {
    if !available() {
        return false;
    }
    // SAFETY: available checks AVX2 support before entering the target function.
    unsafe { x86_64::run(points, dims, out, method) };
    true
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn run<T: crate::Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, crate::Error>],
    method: u8,
) -> bool {
    if !available() {
        return false;
    }
    // SAFETY: NEON is part of every ARM64 target, so the target function is always allowed.
    unsafe { aarch64::run(points, dims, out, method) };
    true
}
