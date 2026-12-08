//! README.md is the crate page on crates.io: it is for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given README.md, when read, then the crate name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-qmc"));
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or_default();
    assert!(description.starts_with("This Rust crate calculates "));
}

#[test]
fn readme_has_install_example_and_licence_in_order() {
    // Given README.md, when read, then installation comes before the example and the licence.
    let install = line_of("## Install");
    let example = line_of("## Example");
    let licence = line_of("## Citations and licence");
    assert!(install.is_some(), "no Install heading");
    assert!(install < example, "Install must come before Example");
    assert!(example < licence, "Example must come before the licence");
    assert!(README.contains("cargo add ricemath-qmc"));
    if let Some(languages) = line_of("## Other languages") {
        assert!(example < Some(languages));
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
    ] {
        assert!(!README.contains(text), "README.md has: {text}");
    }
}

#[test]
fn readme_gives_each_language_a_status_and_a_document() {
    // Given README.md, when read, then each language has a header, a status and a document link.
    let languages = README
        .split("\n## Other languages\n")
        .nth(1)
        .unwrap_or_default();
    let languages = languages.split("\n## ").next().unwrap_or_default();
    let expected = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
    ];
    let sections: Vec<&str> = languages.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), expected.len());
    for (section, (name, document)) in sections.iter().zip(expected) {
        assert_eq!(section.lines().next(), Some(name));
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "no status: {name}"
        );
        assert!(section.contains(&format!("[{document}]({document})")));
    }
}
