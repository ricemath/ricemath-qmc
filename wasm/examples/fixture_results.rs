//! Native wire results for cross-language fixture replay.
use ricemath_qmc::{self as q, Float};
use ricemath_qmc_wasm::{FUNCTION_NAMES, Fault, call};
use std::{
    collections::BTreeMap,
    error::Error,
    io::{self, Write},
};
type Row = BTreeMap<&'static str, &'static str>;
type Result<T> = core::result::Result<T, Box<dyn Error>>;
fn rows(text: &'static str) -> Vec<Row> {
    let mut lines = text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty());
    let names: Vec<_> = lines.next().unwrap_or_default().split('\t').collect();
    lines
        .map(|s| names.iter().copied().zip(s.split('\t')).collect())
        .collect()
}
fn get(r: &Row, key: &str) -> &'static str {
    r.get(key).copied().unwrap_or("-")
}
fn num(r: &Row, key: &str) -> Result<u64> {
    let s = get(r, key);
    Ok(if s == "-" { 0 } else { s.parse()? })
}
fn numeric(n: u64) -> Result<f64> {
    Ok(f64::from(u32::try_from(n)?))
}
fn list(s: &str, bits: bool) -> Result<Vec<f64>> {
    s.split(',')
        .filter(|s| !s.is_empty() && *s != "-")
        .map(|s| {
            Ok(if bits {
                f64::from_bits(s.parse()?)
            } else {
                s.parse()?
            })
        })
        .collect()
}
fn generated<T: Float>(set: &str, n: u64, dim: usize) -> Result<Vec<f64>> {
    let mut out = vec![T::ZERO; usize::try_from(n)? * dim];
    let g: Vec<_> = (0..dim)
        .map(|j| u64::try_from(2 * j + 1))
        .collect::<core::result::Result<_, _>>()?;
    let mut seed = 42_u32;
    for (i, row) in out.chunks_mut(dim).enumerate() {
        let i = u64::try_from(i)?;
        match set {
            "halton" => q::halton_point(i, row)?,
            "sobol" => q::sobol_point(i, row)?,
            "hammersley" => q::hammersley_point(i, n, row)?,
            "lattice" => q::lattice_point(i, n, &g, row)?,
            "vdc" => row.fill(q::van_der_corput(i)),
            "equal" => row.fill(T::HALF),
            "one" => row.fill(T::ONE),
            "zero" => {}
            "corners" => row.fill(if i % 2 == 0 { T::ZERO } else { T::ONE }),
            "uniform" => {
                for x in row {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    *x = T::from_u64(u64::from(seed >> 16)) / T::from_f64(65_536.0);
                }
            }
            _ => return Err(format!("unknown set {set}").into()),
        }
    }
    Ok(out.into_iter().map(Float::to_f64).collect())
}
fn points<T: Float>(r: &Row, dim: u64, sets: &[Row]) -> Result<Vec<f64>> {
    let set = get(r, "set");
    let dim = usize::try_from(dim)?;
    if get(r, "weights") != "-" && set.starts_with("error_") {
        return Ok(vec![get(r, "n").parse()?; get(r, "o").parse()?]);
    }
    if set.starts_with("error_") {
        return Ok(match set {
            "error_empty" => vec![],
            "error_short" => vec![0.5],
            "error_odd" => vec![0.5, 0.5, 0.0],
            "error_nan" | "error_dim" => vec![f64::NAN; dim.max(1)],
            "error_low" => vec![-0.1; dim],
            "error_high" => vec![1.1; dim],
            "error_infinity" => vec![f64::INFINITY; dim],
            "error_negative_infinity" => vec![f64::NEG_INFINITY; dim],
            "error_work" => vec![0.5; dim],
            _ => return Err(format!("unknown error set {set}").into()),
        });
    }
    let mut p = Vec::new();
    for row in sets.iter().filter(|s| get(s, "set") == set) {
        p.extend(list(get(row, "point"), false)?);
    }
    if !p.is_empty() {
        return Ok(p);
    }
    generated::<T>(set.split(':').next().unwrap_or_default(), num(r, "n")?, dim)
}
fn arguments<T: Float>(id: u32, r: &Row, cases: &[Row], sets: &[Row]) -> Result<Vec<f64>> {
    let (n, a, b, dim) = (num(r, "n")?, num(r, "a")?, num(r, "b")?, num(r, "dim")?);
    let u = f64::from_bits;
    let d = numeric(dim)?;
    let case = cases.iter().find(|c| get(c, "case") == get(r, "case"));
    let g = list(
        case.map_or(get(r, "generator"), |c| get(c, "generator")),
        true,
    )?;
    let args = match id {
        0 | 36 => vec![u(n), numeric(a)?],
        1 | 2 | 5 => vec![u(n)],
        4 => vec![numeric(n)?],
        3 | 7 => vec![u(n), u(b)],
        6 => vec![u(n), numeric(a)?],
        9 | 38 => vec![u(n), numeric(a)?, u(b)],
        8 | 18 | 19 => vec![u(n), d],
        10 | 12 | 39 => vec![u(n), u(b), d],
        11 => vec![u(n), u(a), d],
        40..=44 => vec![u(n), if id >= 43 { numeric(a)? } else { u(a) }, d],
        13 => vec![u(n), u(a), d],
        14 => vec![u(n), d, numeric(a)?],
        15 => vec![u(n), u(b), numeric(a)?],
        16 | 17 => {
            let mut v = vec![u(n), u(a), d];
            if id == 17 {
                v.push(numeric(u64::try_from(g.len())?)?);
            }
            v.extend(g);
            if id == 17 {
                v.extend(list(case.map_or("-", |c| get(c, "shift")), false)?);
            }
            v
        }
        35 | 37 => {
            let mut v = vec![u(num(r, "i")?), numeric(num(r, "m_max")?)?, d];
            v.extend(g);
            v
        }
        33 | 34 => {
            let w = list(get(r, "weights"), false)?;
            let n = num(r, "n_points")?;
            let mut v = vec![
                u(n),
                numeric(u64::try_from(if id == 33 { w.len() } else { g.len() })?)?,
            ];
            if id == 33 {
                v.push(numeric(n.min(1 << 20))?);
            } else {
                v.extend(g);
            }
            v.extend(w);
            v
        }
        23..=32 => {
            let set = get(r, "set");
            let mut dim = if get(r, "dim") != "-" {
                dim
            } else if let Some((_, s)) = set.split_once(':') {
                s.parse()?
            } else if id == 31 {
                1
            } else {
                2
            };
            if set == "error_dim" {
                dim = 0;
            }
            let p = points::<T>(r, dim, sets)?;
            let len = numeric(u64::try_from(p.len())?)?;
            let mut v = vec![if id >= 31 {
                if set == "error_work" { 0.0 } else { len }
            } else {
                numeric(dim)?
            }];
            if id == 29 || id == 30 {
                v.push(len);
            }
            v.extend(p);
            if id == 29 || id == 30 {
                v.extend(if set.starts_with("error_") {
                    vec![get(r, "weights").parse()?; get(r, "x").parse()?]
                } else {
                    list(get(r, "weights"), false)?
                });
            }
            v
        }
        _ => return Err(format!("unmapped function {id}").into()),
    };
    Ok(args)
}
fn expected(r: &Row) -> Option<(&str, &str)> {
    if let Some((kind, field)) = get(r, "error").split_once(':') {
        return Some((kind, field));
    }
    if get(r, "variant") == "error" {
        return Some((
            if get(r, "k") == "length" {
                "length"
            } else {
                "either"
            },
            get(r, "o"),
        ));
    }
    if get(r, "set").starts_with("error_") {
        return Some(if get(r, "weights") != "-" {
            (get(r, "scale"), get(r, "k"))
        } else {
            ("either", get(r, "k"))
        });
    }
    None
}
fn emit<T: Float>(
    writer: &mut impl Write,
    id: u32,
    case: &str,
    args: &[f64],
    want: Option<(&str, &str)>,
) -> Result<()> {
    let mut out = Vec::new();
    let (status, field) = match call::<T>(id, args, &mut out) {
        Ok(()) => {
            assert!(want.is_none(), "{case}: expected {want:?}");
            (0, "-")
        }
        Err(Fault::BadCall(reason)) => return Err(format!("{case}: BadCall {id}: {reason}").into()),
        Err(Fault::Core(f)) => {
            let detail = f.detail();
            let actual = detail
                .field
                .iter()
                .map(|x| x.to_ne_bytes()[0])
                .take_while(|x| *x != 0)
                .collect::<Vec<_>>();
            let (kind, field) = want.ok_or_else(|| format!("{case}: unexpected {f:?}"))?;
            assert!(
                actual == field.as_bytes()
                    && (kind == "either"
                        || detail.code % 256 == if kind == "length" { 2 } else { 1 }),
                "{case}: expected {want:?}, got {f:?}"
            );
            out.clear();
            (detail.code, field)
        }
    };
    let hex = |s: &[f64]| {
        if s.is_empty() {
            "-".to_owned()
        } else {
            s.iter()
                .map(|x| format!("{:016x}", x.to_bits()))
                .collect::<Vec<_>>()
                .join(",")
        }
    };
    writeln!(
        writer,
        "R\tf{}\t{id}\t{case}\t{}\t{}\t{status}\t{field}",
        T::MANTISSA_DIGITS + if T::MANTISSA_DIGITS == 53 { 11 } else { 8 },
        hex(args),
        hex(&out)
    )?;
    Ok(())
}
fn replay<T: Float>(
    writer: &mut impl Write,
    file: &str,
    text: &'static str,
    cases: &[Row],
    sets: &[Row],
) -> Result<usize> {
    let mut count = 0;
    for (i, r) in rows(text).iter().enumerate() {
        let name = get(r, "function");
        let id = u32::try_from(
            FUNCTION_NAMES
                .iter()
                .position(|n| n.to_str() == Ok(name))
                .ok_or_else(|| format!("unknown function {name}"))?,
        )?;
        let args = arguments::<T>(id, r, cases, sets)?;
        emit::<T>(writer, id, &format!("{file}:{}", i + 1), &args, expected(r))?;
        count += 1;
        // Reuse eligible fixture inputs to cover the reusable-table entry points.
        if matches!(id, 18 | 19) && (1..=64).contains(&num(r, "dim")?) && expected(r).is_none() {
            let mut table = vec![numeric(num(r, "dim")?)?];
            table.extend(&args);
            emit::<T>(
                writer,
                if id == 18 { 21 } else { 20 },
                &format!("{file}:{}:table", i + 1),
                &table,
                None,
            )?;
            count += 1;
            if id == 18 {
                table.insert(2, 1.0);
                emit::<T>(writer, 22, &format!("{file}:{}:batch", i + 1), &table, None)?;
                count += 1;
            }
        }
        if id == 35 {
            emit::<T>(
                writer,
                37,
                &format!("{file}:{}:integer", i + 1),
                &args,
                expected(r),
            )?;
            count += 1;
        }
    }
    Ok(count)
}
fn main() -> Result<()> {
    let cases = rows(include_str!("../../tests/fixtures/cases.tsv"));
    let sets = rows(include_str!("../../tests/fixtures/sets.tsv"));
    let mut writer = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! files { ($t:ty; $($path:literal),* $(,)?) => { $(count+=replay::<$t>(&mut writer,$path,include_str!(concat!("../../tests/",$path)),&cases,&sets)?;)* }; }
    files!(f64; "fixtures/points.tsv","fixtures/integers.tsv","fixtures/discrepancy.tsv","data/cbc.tsv","data/embedded_lattice.tsv","data/interlaced.tsv","data/lattice_criterion.tsv","data/lms_sobol.tsv","data/permuted_halton.tsv","data/star.tsv","data/symmetric_unanchored.tsv","data/weighted_discrepancy.tsv");
    files!(f32; "fixtures/points_f32.tsv","fixtures/discrepancy_f32.tsv","data/cbc_f32.tsv","data/embedded_lattice_f32.tsv","data/interlaced_f32.tsv","data/lattice_criterion_f32.tsv","data/lms_sobol_f32.tsv","data/permuted_halton_f32.tsv","data/star_f32.tsv","data/symmetric_unanchored_f32.tsv","data/weighted_discrepancy_f32.tsv");
    for (i, r) in cases.iter().enumerate() {
        let g = list(get(r, "generator"), true)?;
        let mut args = vec![
            f64::from_bits(0),
            f64::from_bits(1),
            numeric(u64::try_from(g.len())?)?,
        ];
        args.extend(g);
        emit::<f64>(
            &mut writer,
            16,
            &format!("fixtures/cases.tsv:{}", i + 1),
            &args,
            None,
        )?;
        count += 1;
    }
    for (i, r) in sets.iter().enumerate() {
        let p = list(get(r, "point"), false)?;
        let mut args = vec![numeric(u64::try_from(p.len())?)?];
        args.extend(p);
        emit::<f64>(
            &mut writer,
            23,
            &format!("fixtures/sets.tsv:{}", i + 1),
            &args,
            None,
        )?;
        count += 1;
    }
    writeln!(writer, "END {count}")?;
    Ok(())
}
