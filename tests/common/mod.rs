//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! - [`replay_points`]: a point function against `tests/fixtures/points.tsv` (f64) or
//!   `points_f32.tsv` (f32).
//! - [`replay_integers`]: an integer function against `integers.tsv`.
//! - [`replay_discrepancy`]: a discrepancy against `discrepancy.tsv` or
//!   `discrepancy_f32.tsv`, with the point sets of `sets.tsv`.
//! - Route P helpers: [`stratified`], [`is_net_base2`], [`in_unit_interval`].
//!
//! The rules of the routes O, X and P are written in the header of each fixture file and in
//! the doc of each helper. A helper collects every failed check and panics at the end with
//! the text `failed rows` and the list. `tests/replay_guard.rs` proves that the helpers
//! reject wrong results.
//!
//! Each consumer references the shared helper entry points it does not replay itself.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_qmc::{Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<base>.tsv` (f64) or `<base>_f32.tsv` (f32).
    pub(crate) fn read<T: Float>(base: &str) -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file(&format!("{base}.tsv"))
        } else {
            Self::read_file(&format!("{base}_f32.tsv"))
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| fixture_failure(format!("{}: {e}", path.display())));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| fixture_failure(format!("{name}: no column line")))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| fixture_failure(format!("{}: no column {column}", self.name)))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| fixture_failure(format!("bad number {field:?}: {e}")))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// An optional integer field (`-` is none).
pub(crate) fn int(field: &str) -> Option<u64> {
    (field != "-").then(|| {
        field
            .parse()
            .unwrap_or_else(|e| fixture_failure(format!("bad integer {field:?}: {e}")))
    })
}

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The arguments of one call of a point or integer function: one group of consecutive rows
/// of a fixture file with the same function and arguments. The meaning of `n`, `dim`, `a`
/// and `b` for each function is in the header of `points.tsv` and `integers.tsv`.
#[derive(Clone, Debug, Default)]
pub(crate) struct Arguments {
    /// The case id of `cases.tsv`, or `-`.
    pub case: String,
    /// The index (or the first argument).
    pub n: u64,
    /// The length of `out` (the dimension); for `korobov_generator` the length of `out`.
    pub dim: usize,
    /// The third argument, if the function has one.
    pub a: Option<u64>,
    /// The fourth argument (a seed, or `n_points` of `korobov_generator`), if any.
    pub b: Option<u64>,
    /// The generating vector of the case (`cases.tsv`), else empty.
    pub generator: Vec<u64>,
    /// The shift of the case (`cases.tsv`), else empty.
    pub shift: Vec<f64>,
}

impl Arguments {
    /// `a`, which the function of the row must have.
    pub(crate) fn a(&self) -> u64 {
        required(self.a, "the row has no argument a")
    }
    /// `b`, which the function of the row must have.
    pub(crate) fn b(&self) -> u64 {
        required(self.b, "the row has no argument b")
    }
    /// A zero slice of length `dim` of the type.
    pub(crate) fn out<T: Float>(&self) -> Vec<T> {
        vec![T::ZERO; self.dim]
    }
    /// The shift of the case in the type (exact: each shift value is an f32 value).
    pub(crate) fn shift_of<T: Float>(&self) -> Vec<T> {
        self.shift.iter().map(|&v| T::from_f64(v)).collect()
    }
}

/// The arguments of one fixture call.
pub(crate) type Case = Arguments;

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The fixture rows of the function (one row per coordinate, and one per error case).
    pub rows: usize,
    /// The rows that must give an error.
    pub error_rows: usize,
    /// The rows with a route X value.
    pub x_rows: usize,
    /// The largest route O error in units of `eps * scale` (discrepancies only; 0 for the
    /// exact point functions).
    pub worst: f64,
}

fn cases() -> HashMap<String, (Vec<u64>, Vec<f64>)> {
    let t = Table::read_file("cases.tsv");
    let (c, g, s) = (t.col("case"), t.col("generator"), t.col("shift"));
    t.rows
        .iter()
        .map(|r| {
            let generator = entry(r, g)
                .split(',')
                .map(|v| required(int(v), "generator"))
                .collect();
            let shift = if entry(r, s) == "-" {
                Vec::new()
            } else {
                entry(r, s).split(',').map(num).collect()
            };
            (entry(r, c).clone(), (generator, shift))
        })
        .collect()
}

/// One call of a fixture: the arguments, then the expected outputs (one field per output
/// coordinate, with the route X field) or the expected error code.
struct Group {
    case: Case,
    at: String,
    error: Option<String>,
    outputs: Vec<(String, String)>,
}

fn groups(t: &Table, function: &str, x_col: Option<usize>) -> Vec<Group> {
    let (cf, cc, cn, cd) = (t.col("function"), t.col("case"), t.col("n"), t.col("dim"));
    let (ca, cb, cj, co, ce) = (
        t.col("a"),
        t.col("b"),
        t.col("j"),
        t.col("o"),
        t.col("error"),
    );
    let all_cases = cases();
    let mut out: Vec<Group> = Vec::new();
    for r in t.rows.iter().filter(|r| entry(r, cf) == function) {
        let key = [
            entry(r, cc),
            entry(r, cn),
            entry(r, cd),
            entry(r, ca),
            entry(r, cb),
        ];
        let first = entry(r, cj) == "-" || entry(r, cj) == "0";
        if first {
            let (generator, shift) = if entry(r, cc) == "-" {
                (Vec::new(), Vec::new())
            } else {
                required(all_cases.get(entry(r, cc)), "unknown case").clone()
            };
            out.push(Group {
                case: Case {
                    case: entry(r, cc).clone(),
                    n: int(entry(r, cn)).unwrap_or(0),
                    dim: required(entry(r, cd).parse().ok(), "dim"),
                    a: int(entry(r, ca)),
                    b: int(entry(r, cb)),
                    generator,
                    shift,
                },
                at: format!(
                    "{} {function} case={} n={} dim={} a={} b={}",
                    t.name,
                    entry(&key, 0),
                    entry(&key, 1),
                    entry(&key, 2),
                    entry(&key, 3),
                    entry(&key, 4)
                ),
                error: (entry(r, ce) != "-").then(|| entry(r, ce).clone()),
                outputs: Vec::new(),
            });
        }
        let g = required(out.last_mut(), "a group starts with j 0 or -");
        if g.error.is_none() {
            assert_eq!(
                *entry(r, cj),
                g.outputs.len().to_string(),
                "{}: j order",
                g.at
            );
            let x = x_col.map_or_else(|| "-".to_string(), |c| entry(r, c).clone());
            g.outputs.push((entry(r, co).clone(), x));
        }
    }
    assert!(!out.is_empty(), "{}: no rows of {function}", t.name);
    out
}

/// True when `got` is the error that the fixture code names: `invalid:<name>` is
/// [`Error::InvalidInput`] with that name, `length:<name>` is [`Error::LengthMismatch`].
fn error_matches<V>(code: &str, got: &Result<V, Error>) -> bool {
    match (code.split_once(':'), got) {
        (Some(("invalid", want)), Err(Error::InvalidInput { name, .. }))
        | (Some(("length", want)), Err(Error::LengthMismatch { name, .. })) => *name == want,
        _ => false,
    }
}

/// Route P of every point: `0 <= y < 1` (so not NaN and never 1).
pub(crate) fn in_unit_interval(y: f64) -> bool {
    (0.0..1.0).contains(&y)
}

/// Replays every row of `function` in `points.tsv` (or `points_f32.tsv`) through `f`, which
/// gets the arguments of one call and returns the point (or the value) as a `Vec<T>`.
///
/// - Route O: each coordinate equals `o` bit for bit (column `ulps` is 0 in every row: the
///   truncation rule of `PLAN.md` fixes the result); the length equals the fixture length.
/// - Route X: where the row has an `x`, `|y - x| <= 2 * eps`.
/// - Route P: `0 <= y < 1`.
/// - An error row (`invalid:<name>` or `length:<name>`) must give that error.
pub(crate) fn replay_points<T: Float, F: Fn(&Case) -> Result<Vec<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>("points");
    let x_col = t.col("x");
    let mut report = Report::default();
    let mut failures = Vec::new();
    for g in groups(&t, function, Some(x_col)) {
        let got = f(&g.case);
        if let Some(code) = &g.error {
            report.rows += 1;
            report.error_rows += 1;
            if !error_matches(code, &got) {
                failures.push(format!("{}: expected {code}, got {got:?}", g.at));
            }
            continue;
        }
        report.rows += g.outputs.len();
        let y = match got {
            Ok(y) => y,
            Err(e) => {
                failures.push(format!("{}: expected a point, got the error {e:?}", g.at));
                continue;
            }
        };
        if y.len() != g.outputs.len() {
            failures.push(format!(
                "{}: {} coordinates, fixture {}",
                g.at,
                y.len(),
                g.outputs.len()
            ));
            continue;
        }
        for (j, (yj, (o, x))) in y.iter().zip(&g.outputs).enumerate() {
            let (yj, o) = (yj.to_f64(), num(o));
            if yj.to_bits() != o.to_bits() {
                failures.push(format!("{} j={j}: route O: got {yj:e}, oracle {o:e}", g.at));
            }
            if !in_unit_interval(yj) {
                failures.push(format!("{} j={j}: route P: {yj:e} is not in [0, 1)", g.at));
            }
            if let Some(x) = opt(x) {
                report.x_rows += 1;
                if !within((yj - x).abs(), 2.0 * eps::<T>()) {
                    failures.push(format!("{} j={j}: route X: got {yj:e}, x {x:e}", g.at));
                }
            }
        }
    }
    finish(&t.name, &failures);
    write_report(&t.name, function, report);
    report
}

/// Replays every row of `function` in `integers.tsv` through `f`, which returns the integer
/// outputs as a `Vec<u128>`. Route O: each output equals `o` exactly; an error row must give
/// its error.
pub(crate) fn replay_integers<F: Fn(&Case) -> Result<Vec<u128>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read_file("integers.tsv");
    let mut report = Report::default();
    let mut failures = Vec::new();
    for g in groups(&t, function, None) {
        let got = f(&g.case);
        if let Some(code) = &g.error {
            report.rows += 1;
            report.error_rows += 1;
            if !error_matches(code, &got) {
                failures.push(format!("{}: expected {code}, got {got:?}", g.at));
            }
            continue;
        }
        report.rows += g.outputs.len();
        let want: Vec<u128> = g
            .outputs
            .iter()
            .map(|(o, _)| required(o.parse().ok(), "integer"))
            .collect();
        match got {
            Ok(y) if y == want => {}
            other => failures.push(format!("{}: expected {want:?}, got {other:?}", g.at)),
        }
    }
    finish(&t.name, &failures);
    write_report(&t.name, function, report);
    report
}

/// The point sets of `sets.tsv` in the type, by name: `(points, dim)`, the points row by row
/// (exact: each value is an f32 value).
pub(crate) fn point_sets<T: Float>() -> HashMap<String, (Vec<T>, usize)> {
    let t = Table::read_file("sets.tsv");
    let (cs, cp) = (t.col("set"), t.col("point"));
    let mut out: HashMap<String, (Vec<T>, usize)> = HashMap::new();
    for r in &t.rows {
        let p: Vec<T> = entry(r, cp)
            .split(',')
            .map(|v| T::from_f64(num(v)))
            .collect();
        let e = out
            .entry(entry(r, cs).clone())
            .or_insert((Vec::new(), p.len()));
        assert_eq!(e.1, p.len(), "sets.tsv {}: dimension", entry(r, cs));
        e.0.extend(p);
    }
    out
}

/// Replays every row of `function` in `discrepancy.tsv` (or `_f32`) through `f(points, dim)`.
///
/// - Route O: `|y - o| <= k * eps * scale`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` (scipy, float64).
/// - Route P: the result does not change when the points are given in the reverse order
///   (within `2 * k * eps * scale`).
/// - Input checks: `dim = 0` gives `InvalidInput` `"dim"`; an empty slice, a length that is
///   not a multiple of `dim`, a NaN, `-0.5` and `1.5` as a coordinate give `InvalidInput`
///   `"points"`.
pub(crate) fn replay_discrepancy<T: Float, F: Fn(&[T], usize) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>("discrepancy");
    let sets = point_sets::<T>();
    let (cf, cs, co, csc, ck, cx) = (
        t.col("function"),
        t.col("set"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| entry(r, cf) == function) {
        report.rows += 1;
        let at = format!("{} {function} {}", t.name, entry(r, cs));
        let (points, dim) = required(sets.get(entry(r, cs)), "unknown set");
        let (o, scale, k) = (num(entry(r, co)), num(entry(r, csc)), num(entry(r, ck)));
        let unit = eps::<T>() * scale;
        let y = match f(points, *dim) {
            Ok(y) => y.to_f64(),
            Err(e) => {
                failures.push(format!("{at}: expected {o:e}, got the error {e:?}"));
                continue;
            }
        };
        report.worst = report.worst.max((y - o).abs() / unit);
        if !within((y - o).abs(), k * unit) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e} eps*scale, k {k}",
                (y - o).abs() / unit
            ));
        }
        if let Some(x) = opt(entry(r, cx)) {
            report.x_rows += 1;
            if !within((y - x).abs(), k * unit + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
            }
        }
        let reversed: Vec<T> = points.chunks(*dim).rev().flatten().copied().collect();
        match f(&reversed, *dim) {
            Ok(v) if within((v.to_f64() - y).abs(), 2.0 * k * unit) => {}
            other => failures.push(format!("{at}: route P: reverse order gives {other:?}")),
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    let half = T::HALF;
    let bad: [(Vec<T>, usize, &str); 6] = [
        (vec![half, half], 0, "dim"),
        (Vec::new(), 2, "points"),
        (vec![half, half, half], 2, "points"),
        (vec![half, T::from_f64(f64::NAN)], 2, "points"),
        (vec![T::from_f64(-0.5), half], 2, "points"),
        (vec![half, T::from_f64(1.5)], 2, "points"),
    ];
    for (points, dim, name) in bad {
        let got = f(&points, dim);
        if !matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name) {
            failures.push(format!(
                "{function} {points:?} dim={dim}: expected InvalidInput {name}, got {got:?}"
            ));
        }
    }
    finish(&t.name, &failures);
    write_report(&t.name, function, report);
    report
}

/// Route P: the values (in `[0, 1)`) lie one in each of the `count` intervals
/// `[c / count, (c + 1) / count)`; `values.len()` must be `count`. A value at most `1e-6`
/// below a multiple `c / count` counts in the interval that starts there: the
/// truncation of design point Q2 puts an exact multiple (for example `1/3`) just below it.
pub(crate) fn stratified(values: &[f64], count: u64) -> bool {
    let mut seen = vec![false; required(usize::try_from(count).ok(), "count")];
    // Parse independently of the crate conversion code used by point functions.
    let n = required(count.to_string().parse::<f64>().ok(), "count as f64");
    u64::try_from(values.len()).unwrap_or(u64::MAX) == count
        && values.iter().all(|&v| {
            let x = v * n;
            let up = x.ceil();
            let c = if up - x <= 1e-6 * n { up } else { x.floor() };
            // The candidate is integral; parsing checks its sign and usize range.
            let c = if c.abs().to_bits() == 0 {
                Some(0)
            } else {
                c.to_string().parse::<usize>().ok()
            };
            in_unit_interval(v)
                && c.and_then(|c| seen.get_mut(c))
                    .is_some_and(|slot| !core::mem::replace(slot, true))
        })
}

/// Route P: the points (64-bit fixed-point coordinates, row by row, `dim` per point) are a
/// `(t, m, s)`-net in base 2 with `s = dim` and `2^m` points: for every split `d_1 + ... +
/// d_s = m - t`, each box of the leading `d_j` bits of the coordinates holds exactly `2^t`
/// points.
pub(crate) fn is_net_base2(points: &[u64], dim: usize, m: u32, t: u32) -> bool {
    if points.len() != dim << m || t > m {
        return false;
    }
    let mut split = vec![0_u32; dim];
    loop {
        if split.iter().sum::<u32>() == m - t {
            let mut count: HashMap<Vec<u64>, u64> = HashMap::new();
            for p in points.chunks(dim) {
                let key = p
                    .iter()
                    .zip(&split)
                    .map(|(&x, &d)| if d == 0 { 0 } else { x >> (64 - d) })
                    .collect();
                *count.entry(key).or_insert(0) += 1;
            }
            if count.len() != 1 << (m - t) || count.values().any(|&c| c != 1 << t) {
                return false;
            }
        }
        // the next split (an odometer with digits 0 ..= m - t)
        let mut i = 0;
        loop {
            if i == dim {
                return true;
            }
            let digit = required(split.get_mut(i), "split dimension");
            if *digit < m - t {
                *digit += 1;
                break;
            }
            *digit = 0;
            i += 1;
        }
    }
}

// Tests catch fixture failures as panics. The report executable emits the diagnostic
// and fails before it can write a successful report when fixture data is malformed.
fn fixture_failure(message: String) -> ! {
    #[cfg(test)]
    panic!("{message}");
    #[cfg(not(test))]
    {
        use std::io::Write;
        let _ = writeln!(std::io::stderr().lock(), "{message}");
        std::process::exit(1)
    }
}

fn required<T>(value: Option<T>, message: &str) -> T {
    value.unwrap_or_else(|| fixture_failure(message.to_owned()))
}

fn entry<T>(values: &[T], index: usize) -> &T {
    required(values.get(index), "fixture column index out of range")
}

fn write_report(file: &str, function: &str, report: Report) {
    #[cfg(test)]
    eprintln!("{file} {function}: {report:?}");
    #[cfg(not(test))]
    {
        use std::io::Write;
        assert!(writeln!(std::io::stderr().lock(), "{file} {function}: {report:?}").is_ok());
    }
}
