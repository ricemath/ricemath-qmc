//! `mix64` and `dimension_seed` against `tests/fixtures/integers.tsv` (routes O, X and P; see
//! `tests/common/mod.rs`).

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use std::collections::HashSet;

use ricemath_qmc::hash::{dimension_seed, mix64};

#[test]
fn mix64_replays_the_fixtures() {
    let r = common::replay_integers("mix64", |c| Ok(vec![u128::from(mix64(c.n))]));
    assert_eq!((r.rows, r.error_rows), (6, 0));
}

#[test]
fn dimension_seed_replays_the_fixtures() {
    let r = common::replay_integers("dimension_seed", |c| {
        let j = usize::try_from(c.a()).unwrap();
        Ok(vec![u128::from(dimension_seed(c.n, j))])
    });
    assert_eq!((r.rows, r.error_rows), (9, 0));
}

/// Route P: different inputs give different outputs (a bijection), and each input bit
/// changes the output.
#[test]
fn mix64_is_a_bijection_on_a_sample() {
    let inputs: Vec<u64> = (0..4096)
        .chain((0..64).map(|b| 1 << b))
        .chain([u64::MAX])
        .collect();
    let distinct: HashSet<u64> = inputs.iter().copied().collect();
    let outputs: HashSet<u64> = distinct.iter().map(|&x| mix64(x)).collect();
    assert_eq!(outputs.len(), distinct.len());
    for x in [0, 12345, u64::MAX] {
        for b in 0..64 {
            assert_ne!(mix64(x), mix64(x ^ (1 << b)), "x {x} bit {b}");
        }
    }
}

/// Route P: the coordinate seeds are the stated formula, and they differ for each `j`.
#[test]
fn dimension_seed_is_the_stated_formula() {
    for seed in [0, 1, 0xDEAD_BEEF, u64::MAX] {
        let mut seen = HashSet::new();
        for j in 0..1000 {
            let s = dimension_seed(seed, j);
            assert_eq!(s, mix64(seed ^ mix64(j as u64 + 1)));
            assert!(seen.insert(s), "seed {seed} j {j}");
        }
    }
}
