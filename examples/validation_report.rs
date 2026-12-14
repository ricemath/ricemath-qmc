//! Writes the validation report (JSON) to the path that is the first argument.
//!
//! Each entry holds what a replay helper of `tests/common/` measured for one public function
//! and type. The helpers panic on a failed row, so a written report means that every row
//! passed. The output is the same bytes in every run: the order is the order of the modules
//! in `src/lib.rs`, `f64` is before `f32`, and the keys and the number form are fixed.

#[path = "../tests/common/mod.rs"]
mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&[f64], u64) -> bool = common::stratified;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::{
    Error, Float, centered_discrepancy_squared, dimension_seed, halton_point, halton_points,
    hammersley_point, korobov_generator, l2_star_discrepancy_squared, lattice_point,
    leaped_halton_point, mix64, mixture_discrepancy_squared, nth_prime, owen_scramble_u64,
    owen_sobol_point, owen_van_der_corput, radical_inverse, radical_inverse_exact,
    scrambled_halton_point, scrambled_radical_inverse, shifted_lattice_point, sobol_point,
    sobol_point_u64, unit_from_u64, van_der_corput, wrap_around_discrepancy_squared,
};

/// 14 point functions, 4 discrepancies and 4 batches for two types, and 7 integer functions.
const ENTRIES: usize = (14 + 8) * 2 + 7;

/// The report lines, one for each function and type.
#[derive(Debug, Default)]
struct Lines(Vec<String>);

impl Lines {
    fn add(&mut self, name: &str, kind: &str, r: common::Report) {
        self.0.push(format!(
            "{{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \
             \"x_rows\": {}, \"worst\": {:.3e}}}",
            r.rows, r.error_rows, r.x_rows, r.worst
        ));
    }

    fn points(
        &mut self,
        name: &str,
        f64_case: impl Fn(&common::Case) -> Result<Vec<f64>, Error>,
        f32_case: impl Fn(&common::Case) -> Result<Vec<f32>, Error>,
    ) {
        self.add(name, "f64", common::replay_points::<f64, _>(name, f64_case));
        self.add(name, "f32", common::replay_points::<f32, _>(name, f32_case));
    }

    fn integers(&mut self, name: &str, f: impl Fn(&common::Case) -> Result<Vec<u128>, Error>) {
        self.add(name, "integer", common::replay_integers(name, f));
    }

    fn discrepancy(
        &mut self,
        name: &str,
        f64_case: impl Fn(&[f64], usize) -> Result<f64, Error>,
        f32_case: impl Fn(&[f32], usize) -> Result<f32, Error>,
    ) {
        self.add(
            name,
            "f64",
            common::replay_discrepancy::<f64, _>(name, f64_case),
        );
        self.add(
            name,
            "f32",
            common::replay_discrepancy::<f32, _>(name, f32_case),
        );
    }
}

/// An argument that must fit the type of the parameter. A value that does not fit becomes 0,
/// which no row expects, so the replay fails.
fn narrow<T: TryFrom<u64> + Default>(v: u64) -> T {
    T::try_from(v).unwrap_or_default()
}

// One closure for each function and type: the same calls as in the test files of the rows.

fn halton_points_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = vec![T::ZERO; narrow(c.a())];
    halton_points(c.n, c.dim, &mut out)?;
    Ok(out)
}

fn hammersley_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    hammersley_point(c.n, c.a(), &mut out)?;
    Ok(out)
}

fn halton_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    halton_point(c.n, &mut out)?;
    Ok(out)
}

fn lattice_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    lattice_point(c.n, c.a(), &c.generator, &mut out)?;
    Ok(out)
}

fn shifted_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    shifted_lattice_point(c.n, c.a(), &c.generator, &c.shift_of::<T>(), &mut out)?;
    Ok(out)
}

fn owen_sobol_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    owen_sobol_point(c.n, c.b(), &mut out)?;
    Ok(out)
}

fn scrambled_inverse_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    Ok(vec![scrambled_radical_inverse::<T>(
        c.n,
        narrow(c.a()),
        c.b(),
    )?])
}

fn scrambled_halton_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    scrambled_halton_point(c.n, c.b(), &mut out)?;
    Ok(out)
}

fn leaped_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    leaped_halton_point(c.n, c.a(), &mut out)?;
    Ok(out)
}

fn radical_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    Ok(vec![radical_inverse::<T>(c.n, narrow(c.a()))?])
}

fn sobol_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let mut out = c.out::<T>();
    sobol_point(c.n, &mut out)?;
    Ok(out)
}

type Batch<T> =
    fn(&[&[T]], &[usize], &mut [Result<T, Error>]) -> Result<(), ricemath_qmc::BatchError>;

fn batch_report<T: Float>(name: &str, batch: Batch<T>) -> common::Report {
    common::replay_discrepancy::<T, _>(name, |points, dim| {
        let mut out = [Ok(T::ZERO)];
        batch(&[points], &[dim], &mut out).map_err(|_| Error::InvalidInput {
            name: "batch",
            reason: "one-lane slices must have equal lengths",
        })?;
        out[0]
    })
}

fn replay_batches(l: &mut Lines) {
    // Batch lanes use the independent scalar reference rows.
    let batches: [(&str, Batch<f64>, Batch<f32>); 4] = [
        (
            "l2_star_discrepancy_squared",
            ricemath_qmc::l2_star_discrepancy_squared_batch::<f64>,
            ricemath_qmc::l2_star_discrepancy_squared_batch::<f32>,
        ),
        (
            "centered_discrepancy_squared",
            ricemath_qmc::centered_discrepancy_squared_batch::<f64>,
            ricemath_qmc::centered_discrepancy_squared_batch::<f32>,
        ),
        (
            "wrap_around_discrepancy_squared",
            ricemath_qmc::wrap_around_discrepancy_squared_batch::<f64>,
            ricemath_qmc::wrap_around_discrepancy_squared_batch::<f32>,
        ),
        (
            "mixture_discrepancy_squared",
            ricemath_qmc::mixture_discrepancy_squared_batch::<f64>,
            ricemath_qmc::mixture_discrepancy_squared_batch::<f32>,
        ),
    ];
    for (name, batch64, batch32) in batches {
        l.add(&format!("{name}_batch"), "f64", batch_report(name, batch64));
        l.add(&format!("{name}_batch"), "f32", batch_report(name, batch32));
    }
}

fn replay_all() -> Lines {
    let mut l = Lines::default();
    // batch
    l.points("halton_points", halton_points_case, halton_points_case);
    l.points("hammersley_point", hammersley_case, hammersley_case);
    replay_batches(&mut l);
    // discrepancy
    l.discrepancy(
        "l2_star_discrepancy_squared",
        l2_star_discrepancy_squared,
        l2_star_discrepancy_squared,
    );
    l.discrepancy(
        "centered_discrepancy_squared",
        centered_discrepancy_squared,
        centered_discrepancy_squared,
    );
    // discrepancy_periodic
    l.discrepancy(
        "wrap_around_discrepancy_squared",
        wrap_around_discrepancy_squared,
        wrap_around_discrepancy_squared,
    );
    l.discrepancy(
        "mixture_discrepancy_squared",
        mixture_discrepancy_squared,
        mixture_discrepancy_squared,
    );
    // halton
    l.integers("nth_prime", |c| {
        Ok(vec![u128::from(nth_prime(narrow(c.n))?)])
    });
    l.points("halton_point", halton_case, halton_case);
    // hash
    l.integers("mix64", |c| Ok(vec![u128::from(mix64(c.n))]));
    l.integers("dimension_seed", |c| {
        Ok(vec![u128::from(dimension_seed(c.n, narrow(c.a())))])
    });
    // lattice
    l.points("lattice_point", lattice_case, lattice_case);
    l.integers("korobov_generator", |c| {
        let mut out = vec![0_u64; c.dim];
        korobov_generator(c.a(), c.b(), &mut out)?;
        Ok(out.into_iter().map(u128::from).collect())
    });
    l.points("shifted_lattice_point", shifted_case, shifted_case);
    // owen
    l.integers("owen_scramble_u64", |c| {
        Ok(vec![u128::from(owen_scramble_u64(c.n, c.b()))])
    });
    l.points(
        "owen_van_der_corput",
        |c| Ok(vec![owen_van_der_corput(c.n, c.b())]),
        |c| Ok(vec![owen_van_der_corput(c.n, c.b())]),
    );
    // owen_sobol
    l.points("owen_sobol_point", owen_sobol_case, owen_sobol_case);
    // permuted
    l.points(
        "scrambled_radical_inverse",
        scrambled_inverse_case,
        scrambled_inverse_case,
    );
    l.points(
        "scrambled_halton_point",
        scrambled_halton_case,
        scrambled_halton_case,
    );
    l.points("leaped_halton_point", leaped_case, leaped_case);
    // radical
    l.integers("radical_inverse_exact", |c| {
        let (num, den) = radical_inverse_exact(c.n, narrow(c.a()))?;
        Ok(vec![num, den])
    });
    l.points("radical_inverse", radical_case, radical_case);
    l.points(
        "van_der_corput",
        |c| Ok(vec![van_der_corput(c.n)]),
        |c| Ok(vec![van_der_corput(c.n)]),
    );
    l.points(
        "unit_from_u64",
        |c| Ok(vec![unit_from_u64(c.n)]),
        |c| Ok(vec![unit_from_u64(c.n)]),
    );
    // sobol
    l.integers("sobol_point_u64", |c| {
        let mut out = vec![0_u64; c.dim];
        sobol_point_u64(c.n, &mut out)?;
        Ok(out.into_iter().map(u128::from).collect())
    });
    l.points("sobol_point", sobol_case, sobol_case);
    l
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let lines = replay_all().0;
    assert_eq!(lines.len(), ENTRIES, "the number of report entries");
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))?;
    Ok(())
}
