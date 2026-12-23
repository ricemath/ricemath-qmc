//! Given the user page for sobol_point_u64, when its Method line is read, then it names
//! the natural index order that the code uses (src/sobol.rs `sobol_point_u64` calls
//! `coordinate(n, ..)` with no Gray-code step), and not a Gray code.

use std::fs;

fn section_of(page: &str, name: &str) -> String {
    let heading = format!("## {}", name);
    let start = page.find(&heading).expect("function section present");
    let rest = &page[start + heading.len()..];
    match rest.find("\n## ") {
        Some(end) => rest[..end].to_string(),
        None => rest.to_string(),
    }
}

#[test]
fn sobol_point_u64_method_line_uses_natural_order() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/pages/functions.md");
    let page = fs::read_to_string(path).expect("functions page readable");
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
fn sobol_point_u64_source_uses_natural_index() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/sobol.rs");
    let src = fs::read_to_string(path).expect("source readable");
    let start = src
        .find("pub fn sobol_point_u64(")
        .expect("function present");
    let rest = &src[start..];
    let end = rest.find("\n}\n").expect("function end present");
    let body = &rest[..end];
    assert!(body.contains("coordinate(n, &direction_numbers(j))"));
    assert!(!body.contains(">> 1"));
}
