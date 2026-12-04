//! Numbered WebAssembly calls; see docs/wasm.md for the wire format.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for function in 0..=43 {
            STATE.with(|s| { s.borrow_mut().out.push(1.0); });
            assert_eq!(run::<f64>(function), 100);
            STATE.with(|s| assert!(s.borrow().out.is_empty()));
        }
    }
}
