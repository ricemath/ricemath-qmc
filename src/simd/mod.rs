//! Optional processor kernels. Scalar functions define the results.
#[cfg(target_arch = "x86_64")]
mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::env::var_os("RICEMATH_QMC_FORCE_SCALAR").is_none()
            && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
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
