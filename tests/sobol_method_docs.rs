//! Given the user page for sobol_point_u64, when its Method line is read, then it names
//! the natural index order that the code uses (src/sobol.rs `sobol_point_u64` calls
//! `coordinate(n, ..)` with no Gray-code step), and not a Gray code.
//! The same Method sentence must appear on each language page.

use std::fs;

const METHOD_PAGES: [&str; 10] = [
    "README.md",
    "cobol/README.md",
    "docs/c-api.md",
    "docs/excel.md",
    "docs/matlab.md",
    "docs/perl.md",
    "go/README.md",
    "java/README.md",
    "python/README.md",
    "wasm/js/README.md",
];

const GRAY_SENTENCE: &str = "It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.";

fn read_repo(rel: &str) -> String {
    let path = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} readable: {}", rel, e))
}

/// Lower-cases a heading and drops backticks, underscores and spaces, so `SobolPointU64`,
/// `SOBOL_POINT_U64` and `sobol_point_u64` compare equal.
fn squash(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Returns the text under the heading whose name (with or without backticks) is `name`,
/// up to the next heading line of any level.
fn section_of(page: &str, name: &str) -> String {
    let mut lines = page.lines();
    let mut out = String::new();
    let mut inside = false;
    for line in lines.by_ref() {
        if inside {
            if line.starts_with('#') {
                break;
            }
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if line.starts_with('#') {
            if squash(line.trim_start_matches('#')) == squash(name) {
                inside = true;
            }
        }
    }
    assert!(inside, "section {} present", name);
    out
}

/// Returns the Method sentence (from "It combines" to the end of the line) in a section.
fn method_sentence(section: &str) -> String {
    let method = section
        .lines()
        .find(|l| l.contains("**Method:**"))
        .expect("Method line present");
    let start = method.find("It combines").expect("Method sentence present");
    method[start..].trim().to_string()
}

#[test]
fn sobol_point_u64_method_line_uses_natural_order() {
    let page = read_repo("docs/pages/functions.md");
    let section = section_of(&page, "sobol_point_u64");
    let method = section
        .lines()
        .find(|l| l.starts_with("**Method:**"))
        .expect("Method line present");
    assert!(method.contains("natural order"), "Method line: {}", method);
    assert!(
        !method.contains("Gray"),
        "Method line still says Gray: {}",
        method
    );
}

#[test]
fn sobol_point_u64_language_pages_match_functions_method() {
    let functions = read_repo("docs/pages/functions.md");
    let expected = method_sentence(&section_of(&functions, "sobol_point_u64"));
    assert!(
        expected.contains("in natural order"),
        "expected: {}",
        expected
    );
    for rel in METHOD_PAGES {
        let page = read_repo(rel);
        let section = section_of(&page, "sobol_point_u64");
        let got = method_sentence(&section);
        assert_eq!(got, expected, "{}: Method line differs", rel);
        assert!(
            !section.contains(GRAY_SENTENCE),
            "{}: Gray-code Method sentence still present",
            rel
        );
    }
}

#[test]
fn sobol_point_u64_source_uses_natural_index() {
    let src = read_repo("src/sobol.rs");
    let start = src
        .find("pub fn sobol_point_u64(")
        .expect("function present");
    let rest = &src[start..];
    let end = rest.find("\n}\n").expect("function end present");
    let body = &rest[..end];
    assert!(body.contains("coordinate(n, &direction_numbers(j))"));
    assert!(!body.contains(">> 1"));
}
