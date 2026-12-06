//! Checks of the fixture files themselves: each file of a pair holds the same functions and
//! arguments, every function of the plan has rows, the tolerance factors have their floor,
//! and the hard cases of `PLAN.md` are there.

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> u64 = common::Case::a;
const _: fn(&common::Case) -> u64 = common::Case::b;
const _: fn(&common::Case) -> Vec<f64> = common::Case::out::<f64>;
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&[f64], u64) -> bool = common::stratified;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type PointReplay = fn(&common::Case) -> Result<Vec<f64>, ricemath_qmc::Error>;
type IntegerReplay = fn(&common::Case) -> Result<Vec<u128>, ricemath_qmc::Error>;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, ricemath_qmc::Error>;
const _: fn(&str, PointReplay) -> common::Report = common::replay_points::<f64, PointReplay>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use common::{Table, num};

fn names(t: &Table) -> Vec<String> {
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_of_each_pair_hold_the_plan() {
    let points = [
        "halton_point",
        "halton_points",
        "hammersley_point",
        "lattice_point",
        "leaped_halton_point",
        "owen_sobol_point",
        "owen_van_der_corput",
        "radical_inverse",
        "scrambled_halton_point",
        "scrambled_radical_inverse",
        "shifted_lattice_point",
        "sobol_point",
        "unit_from_u64",
        "van_der_corput",
    ];
    let integers = [
        "dimension_seed",
        "korobov_generator",
        "mix64",
        "nth_prime",
        "owen_scramble_u64",
        "radical_inverse_exact",
        "sobol_point_u64",
    ];
    let discrepancy = [
        "centered_discrepancy_squared",
        "l2_star_discrepancy_squared",
        "mixture_discrepancy_squared",
        "wrap_around_discrepancy_squared",
    ];
    let p64 = Table::read::<f64>("points");
    let p32 = Table::read::<f32>("points");
    assert_eq!(names(&p64), points);
    assert_eq!(names(&p32), points);
    assert_eq!(names(&Table::read_file("integers.tsv")), integers);
    assert_eq!(names(&Table::read::<f64>("discrepancy")), discrepancy);
    assert_eq!(names(&Table::read::<f32>("discrepancy")), discrepancy);
    // The two point files have the same arguments row by row.
    assert_eq!(p64.rows.len(), p32.rows.len());
    let args = ["function", "case", "n", "dim", "a", "b", "j", "error"];
    for (a, b) in p64.rows.iter().zip(&p32.rows) {
        for c in args {
            assert_eq!(a[p64.col(c)], b[p32.col(c)], "{c}");
        }
    }
}

#[test]
fn tolerance_factors_have_their_floor() {
    for t in [Table::read::<f64>("points"), Table::read::<f32>("points")] {
        let u = t.col("ulps");
        assert!(t.rows.iter().all(|r| r[u] == "0"), "{}", t.name);
    }
    for t in [
        Table::read::<f64>("discrepancy"),
        Table::read::<f32>("discrepancy"),
    ] {
        let (k, s) = (t.col("k"), t.col("scale"));
        assert!(t.rows.iter().all(|r| num(&r[k]) >= 16.0), "{}", t.name);
        assert!(t.rows.iter().all(|r| num(&r[s]) > 0.0), "{}", t.name);
    }
}

/// The hard cases of `PLAN.md`: index 0, the largest index, a dimension of 1000, a value of
/// the f32 file that rounding to nearest would make 1, a lattice with `N` near `2^64`, and
/// discrepancy sets with points on the boundary and in dimension 20.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read::<f32>("points");
    let (f, n, d, a, o) = (
        t.col("function"),
        t.col("n"),
        t.col("dim"),
        t.col("a"),
        t.col("o"),
    );
    let has = |func: &str, pred: &dyn Fn(&[String]) -> bool| {
        t.rows.iter().any(|r| r[f] == func && pred(r))
    };
    let max = u64::MAX.to_string();
    for func in [
        "radical_inverse",
        "van_der_corput",
        "halton_point",
        "sobol_point",
    ] {
        assert!(has(func, &|r| r[n] == "0"), "{func}: index 0");
        assert!(has(func, &|r| r[n] == max), "{func}: the largest index");
    }
    for func in [
        "halton_point",
        "scrambled_halton_point",
        "sobol_point",
        "owen_sobol_point",
    ] {
        assert!(has(func, &|r| r[d] == "1000"), "{func}: dimension 1000");
    }
    assert!(has("radical_inverse", &|r| r[n] == max
        && r[a] == "2"
        && num(&r[o]).to_bits()
            == (1.0 - f64::from(f32::EPSILON) / 2.0).to_bits()));
    assert!(has("lattice_point", &|r| r[a] == "18446744073709551557"));
    let s = Table::read_file("sets.tsv");
    let sets = names_of(&s, "set");
    for name in ["corners_d2", "lcg32_d20", "one_d3", "same8_d4", "h256_d2"] {
        assert!(sets.contains(&name.to_string()), "{name}");
    }
}

fn names_of(t: &Table, column: &str) -> Vec<String> {
    let c = t.col(column);
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.dedup();
    v
}
