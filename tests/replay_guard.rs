//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the properties of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&Case) -> u64 = Case::a;
const _: fn(&Case) -> u64 = Case::b;
const _: fn(&Case) -> Vec<f64> = Case::out::<f64>;
const _: fn(&Case) -> Vec<f64> = Case::shift_of::<f64>;
const _: fn(&[f64], u64) -> bool = common::stratified;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type PointReplay = fn(&Case) -> Result<Vec<f64>, Error>;
type IntegerReplay = fn(&Case) -> Result<Vec<u128>, Error>;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, Error>;
const _: fn(&str, PointReplay) -> common::Report = common::replay_points::<f64, PointReplay>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use std::collections::HashMap;

use common::{Case, Table, int, num};
use ricemath_qmc::halton::halton_point;
use ricemath_qmc::radical::{radical_inverse, radical_inverse_exact};
use ricemath_qmc::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_points_rejects_a_value_off_by_one_unit_in_the_last_place() {
    common::replay_points::<f64, _>("halton_point", |c| {
        let mut out = c.out::<f64>();
        halton_point(c.n, &mut out)?;
        out[0] = f64::from_bits(out[0].to_bits() + 1);
        Ok(out)
    });
}

/// The naive conversion (rounding to nearest) fails: the truncation rule is what the
/// fixture rows fix.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_points_rejects_rounding_to_nearest() {
    common::replay_points::<f32, _>("radical_inverse", |c| {
        let base = u32::try_from(c.a()).unwrap();
        let (num, den) = radical_inverse_exact(c.n, base)?;
        Ok(vec![f32::from_f64(
            num.to_string().parse::<f64>().unwrap() / den.to_string().parse::<f64>().unwrap(),
        )])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_points_rejects_a_missing_input_check() {
    common::replay_points::<f64, _>("halton_point", |c| {
        let mut out = vec![0.0; c.dim.clamp(1, 1000)];
        halton_point(c.n, &mut out)?;
        Ok(out)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_points_rejects_a_wrong_error_name() {
    common::replay_points::<f64, _>("radical_inverse", |c| {
        let base = u32::try_from(c.a()).unwrap();
        radical_inverse::<f64>(c.n, base)
            .map(|v| vec![v])
            .map_err(|_| Error::InvalidInput {
                name: "n",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_points_rejects_a_coordinate_too_many() {
    common::replay_points::<f64, _>("halton_point", |c| {
        let mut out = vec![0.0; c.dim + 1];
        halton_point(c.n, &mut out)?;
        Ok(out)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_integers_rejects_a_wrong_value() {
    common::replay_integers("radical_inverse_exact", |c| {
        let (num, den) = radical_inverse_exact(c.n, u32::try_from(c.a()).unwrap())?;
        Ok(vec![num, den + u128::from(c.n == 1000)])
    });
}

/// The fixture values of one file, by the arguments of a call.
struct Oracle {
    map: HashMap<String, Result<Vec<String>, String>>,
}

fn key(function: &str, case: &str, n: u64, dim: usize, a: Option<u64>, b: Option<u64>) -> String {
    format!("{function}|{case}|{n}|{dim}|{a:?}|{b:?}")
}

impl Oracle {
    fn new(t: &Table) -> Self {
        let (cf, cc, cn, cd) = (t.col("function"), t.col("case"), t.col("n"), t.col("dim"));
        let (ca, cb, co, ce) = (t.col("a"), t.col("b"), t.col("o"), t.col("error"));
        let mut map: HashMap<String, Result<Vec<String>, String>> = HashMap::new();
        for r in &t.rows {
            let k = key(
                &r[cf],
                &r[cc],
                int(&r[cn]).unwrap_or(0),
                r[cd].parse().unwrap(),
                int(&r[ca]),
                int(&r[cb]),
            );
            if r[ce] == "-" {
                map.entry(k)
                    .or_insert_with(|| Ok(Vec::new()))
                    .as_mut()
                    .unwrap()
                    .push(r[co].clone());
            } else {
                map.insert(k, Err(r[ce].clone()));
            }
        }
        Self { map }
    }

    fn get(&self, function: &str, c: &Case) -> Result<Vec<String>, Error> {
        let k = key(function, &c.case, c.n, c.dim, c.a, c.b);
        match &self.map[&k] {
            Ok(v) => Ok(v.clone()),
            Err(code) => {
                let (kind, name) = code.split_once(':').unwrap();
                let name: &'static str = Box::leak(name.to_string().into_boxed_str());
                Err(if kind == "invalid" {
                    Error::InvalidInput {
                        name,
                        reason: "fixture",
                    }
                } else {
                    Error::LengthMismatch {
                        name,
                        expected: 0,
                        got: 0,
                    }
                })
            }
        }
    }
}

const POINT_FUNCTIONS: [&str; 14] = [
    "radical_inverse",
    "van_der_corput",
    "unit_from_u64",
    "halton_point",
    "scrambled_radical_inverse",
    "scrambled_halton_point",
    "leaped_halton_point",
    "lattice_point",
    "shifted_lattice_point",
    "owen_van_der_corput",
    "sobol_point",
    "owen_sobol_point",
    "hammersley_point",
    "halton_points",
];

const INTEGER_FUNCTIONS: [&str; 7] = [
    "radical_inverse_exact",
    "korobov_generator",
    "owen_scramble_u64",
    "sobol_point_u64",
    "mix64",
    "dimension_seed",
    "nth_prime",
];

const DISCREPANCIES: [&str; 4] = [
    "l2_star_discrepancy_squared",
    "centered_discrepancy_squared",
    "wrap_around_discrepancy_squared",
    "mixture_discrepancy_squared",
];

fn helpers_accept_the_point_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new(&Table::read::<T>("points"));
    let (mut rows, mut error_rows) = (0, 0);
    for function in POINT_FUNCTIONS {
        let r = common::replay_points::<T, _>(function, |c| {
            oracle
                .get(function, c)
                .map(|v| v.iter().map(|s| T::from_f64(num(s))).collect())
        });
        rows += r.rows;
        error_rows += r.error_rows;
    }
    (rows, error_rows)
}

#[test]
fn helpers_accept_the_f64_point_oracle() {
    assert_eq!(helpers_accept_the_point_oracle::<f64>(), (11979, 29));
}

#[test]
fn helpers_accept_the_f32_point_oracle() {
    assert_eq!(helpers_accept_the_point_oracle::<f32>(), (11979, 29));
}

#[test]
fn helpers_accept_the_integer_oracle() {
    let oracle = Oracle::new(&Table::read_file("integers.tsv"));
    let (mut rows, mut error_rows) = (0, 0);
    for function in INTEGER_FUNCTIONS {
        let r = common::replay_integers(function, |c| {
            oracle
                .get(function, c)
                .map(|v| v.iter().map(|s| s.parse().unwrap()).collect())
        });
        rows += r.rows;
        error_rows += r.error_rows;
    }
    assert_eq!((rows, error_rows), (3926, 6));
}

/// A discrepancy from the fixture: the set is found by its points (in either order).
fn oracle_discrepancy<T: Float>(function: &str) -> impl Fn(&[T], usize) -> Result<T, Error> {
    let t = Table::read::<T>("discrepancy");
    let (cf, cs, co) = (t.col("function"), t.col("set"), t.col("o"));
    let sets = common::point_sets::<T>();
    let mut by_points: HashMap<Vec<u64>, f64> = HashMap::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        let (points, dim) = &sets[&r[cs]];
        for order in [false, true] {
            let mut rows: Vec<&[T]> = points.chunks(*dim).collect();
            if order {
                rows.reverse();
            }
            let bits = rows
                .iter()
                .flat_map(|p| p.iter())
                .map(|v| v.to_f64().to_bits());
            by_points.insert(bits.collect(), num(&r[co]));
        }
    }
    move |points: &[T], dim: usize| {
        if dim == 0 {
            return Err(Error::InvalidInput {
                name: "dim",
                reason: "test",
            });
        }
        let bad = points.is_empty()
            || points.len() % dim != 0
            || points.iter().any(|v| !(0.0..=1.0).contains(&v.to_f64()));
        if bad {
            return Err(Error::InvalidInput {
                name: "points",
                reason: "test",
            });
        }
        let bits: Vec<u64> = points.iter().map(|v| v.to_f64().to_bits()).collect();
        Ok(T::from_f64(by_points[&bits]))
    }
}

#[test]
fn helpers_accept_the_discrepancy_oracle() {
    for function in DISCREPANCIES {
        let r = common::replay_discrepancy::<f64, _>(function, oracle_discrepancy(function));
        assert_eq!((r.rows, r.x_rows), (12, 12));
        let r = common::replay_discrepancy::<f32, _>(function, oracle_discrepancy(function));
        assert_eq!((r.rows, r.x_rows), (12, 12));
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_discrepancy_rejects_a_small_relative_error() {
    let f = oracle_discrepancy::<f64>("centered_discrepancy_squared");
    common::replay_discrepancy::<f64, _>("centered_discrepancy_squared", |p, d| {
        f(p, d).map(|v| v * (1.0 + 1e-9))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_discrepancy_rejects_a_missing_input_check() {
    let f = oracle_discrepancy::<f32>("l2_star_discrepancy_squared");
    common::replay_discrepancy::<f32, _>("l2_star_discrepancy_squared", |p, d| {
        if p.iter().any(|v| v.is_nan()) {
            Ok(0.0)
        } else {
            f(p, d)
        }
    });
}

/// Route P helpers: a stratified set passes and a set with two points in one interval does
/// not; the first 8 van der Corput values in two coordinates (`x`, `x`) are not a net with
/// `t = 0`, the pair (`x`, reversed index) is.
#[test]
fn the_property_helpers_reject_bad_sets() {
    let v: Vec<f64> = (0..8).map(|i| f64::from(i) / 8.0 + 0.01).collect();
    assert!(common::stratified(&v, 8));
    let mut w = v.clone();
    w[1] = w[0];
    assert!(!common::stratified(&w, 8));
    let pairs = |second: &dyn Fn(u64) -> u64| -> Vec<u64> {
        (0..8_u64)
            .flat_map(|i| [i.reverse_bits(), second(i)])
            .collect()
    };
    assert!(common::is_net_base2(&pairs(&|i| i << 61), 2, 3, 0));
    assert!(!common::is_net_base2(
        &pairs(&|i| i.reverse_bits()),
        2,
        3,
        0
    ));
    assert!(common::is_net_base2(&pairs(&|i| i.reverse_bits()), 2, 3, 3));
}

/// Fixture parsing failures retain a diagnostic panic payload for test consumers.
#[test]
#[should_panic(expected = "bad number")]
fn malformed_number_is_rejected() {
    common::num("not a number");
}

#[test]
#[should_panic(expected = "bad integer")]
fn malformed_integer_is_rejected() {
    common::int("not an integer");
}

#[test]
#[should_panic(expected = "no column absent")]
fn absent_fixture_column_is_rejected() {
    Table::read_file("cases.tsv").col("absent");
}

/// Checked interval indices must preserve boundary handling and reject invalid values.
#[test]
fn stratification_checks_boundaries_and_invalid_values() {
    assert!(common::stratified(&[-0.0, 0.25, 0.5, 0.75], 4));
    assert!(common::stratified(&[], 0));
    assert!(!common::stratified(&[0.0, 0.0], 2));
    assert!(!common::stratified(&[0.0], 2));
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, 1.0] {
        assert!(!common::stratified(&[value], 1));
    }
}
