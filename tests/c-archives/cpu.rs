//! Tells whether this processor has a given x86-64 level.
//! Usage: `cpu <x86-64-v3|x86-64-v4>`. Exit 0: the level is present. Exit 3: only v4 is missing.
//! Exit 1: v3 is missing, or the argument or the processor is not supported.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let code = match level.as_str() {
        "x86-64-v3" => i32::from(!has_v3()),
        "x86-64-v4" if has_v4() => 0,
        "x86-64-v4" if has_v3() => 3,
        _ => 1,
    };
    std::process::exit(code);
}
