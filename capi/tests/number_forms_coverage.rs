//! The coverage test of the number forms: the C header has each form that docs/number-forms.tsv
//! lists, and no other. The test reads two files as text and uses no network.
use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(full).unwrap_or_default()
}

/// The rows of the list as (function, f32, ratio, integer) columns.
fn rows(list: &str) -> Vec<(String, String, String, String)> {
    let mut lines = list.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let at = |name: &str| head.iter().position(|c| *c == name).unwrap_or(usize::MAX);
    let (function, f32_at, ratio, integer) =
        (at("function"), at("f32"), at("ratio"), at("integer"));
    let cell = |cells: &[&str], k: usize| cells.get(k).copied().unwrap_or_default().to_string();
    lines
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .map(|c| {
            (
                cell(&c, function),
                cell(&c, f32_at),
                cell(&c, ratio),
                cell(&c, integer),
            )
        })
        .collect()
}

fn declared(header: &str, name: &str) -> bool {
    header.contains(&format!(" rm_qmc_{name}(")) || header.contains(&format!("*rm_qmc_{name}("))
}

#[test]
fn given_a_form_in_the_list_when_the_header_is_read_then_it_has_the_export() {
    let header = read("capi/include/ricemath_qmc.h");
    assert!(!header.is_empty(), "the header is not read");
    let mut seen = 0;
    for (function, _, ratio, integer) in rows(&read("docs/number-forms.tsv")) {
        if declared(&header, &function) {
            seen += 1;
            assert_eq!(
                declared(&header, &format!("{function}_ratio")),
                ratio != "-",
                "{function}_ratio"
            );
            assert_eq!(
                declared(&header, &format!("{function}_i64")),
                integer == "yes",
                "{function}_i64"
            );
        }
    }
    assert!(seen > 30, "the list names {seen} functions of the header");
}

#[test]
fn given_a_function_of_the_list_when_the_header_has_an_f32_export_then_the_list_has_the_form() {
    let header = read("capi/include/ricemath_qmc.h");
    assert!(!header.is_empty(), "the header is not read");
    for (function, f32_form, _, _) in rows(&read("docs/number-forms.tsv")) {
        if declared(&header, &function) {
            assert_eq!(
                declared(&header, &format!("{function}_f32")),
                f32_form != "-",
                "{function}_f32 must match the list"
            );
        }
    }
}

#[test]
fn given_a_ratio_or_i64_export_when_the_list_is_read_then_its_plain_function_is_listed() {
    let header = read("capi/include/ricemath_qmc.h");
    assert!(!header.is_empty(), "the header is not read");
    let listed: Vec<String> = rows(&read("docs/number-forms.tsv"))
        .into_iter()
        .map(|r| r.0)
        .collect();
    for name in header
        .split(" rm_qmc_")
        .skip(1)
        .filter_map(|r| r.split('(').next())
    {
        for end in ["_ratio", "_i64"] {
            if let Some(plain) = name.strip_suffix(end) {
                assert!(
                    listed.iter().any(|f| f == plain),
                    "{name} has no row in the list"
                );
            }
        }
    }
}
