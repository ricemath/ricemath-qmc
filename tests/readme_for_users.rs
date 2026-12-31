//! README.md is the crate page on crates.io: it is for users of the crate.

#[path = "generated_forms/mod.rs"]
mod generated_forms;

const README: &str = include_str!("../README.md");
const LIB: &str = include_str!("../src/lib.rs");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_name_languages_and_a_description() {
    // Given README.md, when its start is read, then the crate name, the Languages line and a
    // plain description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-qmc"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .unwrap_or_default()
            .starts_with("**Languages:** ")
    );
    let head = README.split("\n## Install").next().unwrap_or_default();
    assert!(head.contains("Some jobs need many sample points"));
    assert!(head.contains("This Rust crate calculates "));
}

#[test]
fn readme_has_the_sections_in_order() {
    // Given README.md, when read, then the sections come in the agreed order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let lines: Vec<Option<usize>> = order.iter().map(|h| line_of(h)).collect();
    for (heading, line) in order.iter().zip(&lines) {
        assert!(line.is_some(), "no heading: {heading}");
    }
    assert!(
        lines.windows(2).all(|w| w[0] < w[1]),
        "wrong order: {lines:?}"
    );
    assert!(README.contains("cargo add ricemath-qmc"));
    assert_eq!(line_of("## Other languages"), None);
}

#[test]
fn readme_has_a_section_for_each_public_function() {
    // Given the root re-exports, when README.md is read, then each function has a section
    // with the seven parts.
    let mut names: Vec<String> = Vec::new();
    for statement in LIB.split(';') {
        let Some((_, export)) = statement.rsplit_once("\npub use ") else {
            continue;
        };
        let Some((_, list)) = export.rsplit_once("::") else {
            continue;
        };
        for name in list.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            // Generated forms inherit the plain function's documentation.
            if name.starts_with(|c: char| c.is_ascii_lowercase())
                && !generated_forms::names().contains(name)
            {
                names.push(name.to_string());
            }
        }
    }
    names.push("SobolTable::new".to_string());
    assert!(names.len() >= 29);
    for name in &names {
        let heading = format!("\n### `{name}`\n");
        let section = README
            .split(&heading)
            .nth(1)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let section = section.split("\n### ").next().unwrap_or_default();
        for part in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            "\n  - ",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:** ",
        ] {
            assert!(section.contains(part), "{name} has no part: {part}");
        }
    }
}

#[test]
fn readme_has_release_notes_footer_and_no_progress_table() {
    // Given README.md, when searched, then it has dated release notes, the footer, and no
    // progress table.
    let notes = README
        .split("\n## Release notes\n")
        .nth(1)
        .unwrap_or_default();
    assert!(notes.contains("### 0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)"));
    assert!(notes.contains("0.1.0 (2026-12-08)"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence"));
    assert!(README.contains("Apache Licence 2.0"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("| Status |"));
    assert!(!README.contains("| Done |"));
}

#[test]
fn readme_links_are_absolute_or_in_page() {
    // Given README.md, when its links are read, then each is absolute, in-page, or the
    // MATLAB and Excel XLL guide links required by the binding documentation.
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://")
                || target.starts_with('#')
                || target == "docs/matlab.md"
                || target == "docs/excel-xll.md",
            "relative link: {target}"
        );
    }
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given README.md, when searched, then it has no text about the work on the repository.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
        "PLAN.md",
        "fixture",
        "route O",
        "route X",
    ] {
        assert!(!README.contains(text), "README.md has: {text}");
    }
}
