//! Given public Rust functions, the documentation lint reports missing sections.

use core::error::Error;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run_python(command: &mut Command) -> Option<Output> {
    match command.output() {
        Ok(output) => Some(output),
        Err(error) => {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: python3: {error}"
            );
            eprintln!("SKIP: python3 cannot start: {error}");
            None
        }
    }
}

static NEXT_CASE: AtomicUsize = AtomicUsize::new(0);

fn check(source: &str) -> Result<Option<Output>, Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let case = NEXT_CASE.fetch_add(1, Ordering::Relaxed);
    let directory = root.join(format!(
        "target/fn-docs-tests/{}-{case}",
        std::process::id()
    ));
    fs::create_dir_all(&directory)?;
    let source_path = directory.join("sample.rs");
    fs::write(&source_path, source)?;
    Ok(run_python(
        Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/lint/check_fn_docs.py"))
            .arg(source_path),
    ))
}

#[test]
fn given_complete_docs_when_linted_then_pass() -> Result<(), Box<dyn Error>> {
    let Some(output) =
        check("/// # Usage\n/// # Examples\n/// # See also\n#[must_use]\npub fn good() {}\n")?
    else {
        return Ok(());
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[test]
fn given_missing_sections_when_linted_then_report_location() -> Result<(), Box<dyn Error>> {
    let Some(output) = check("\npub fn missing() {}\n")? else {
        return Ok(());
    };
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout)?;
    assert!(diagnostic.contains("sample.rs:2: missing: missing # Usage, # Examples, # See also"));
    Ok(())
}

#[test]
fn given_result_return_when_linted_then_require_errors() -> Result<(), Box<dyn Error>> {
    let docs = "/// # Usage\n/// # Examples\n/// # See also\n";
    for signature in [
        "pub fn fallible() -> Result<(), Error> {}",
        "pub\nfn fallible<T>(\n input: T,\n) -> core::result::Result<T, Error>\nwhere T: Copy\n{}",
        "pub fn fallible<F: Fn() -> ()>(f: F) -> ::core::result::Result<(), Error> {}",
    ] {
        let Some(output) = check(&format!("{docs}{signature}"))? else {
            return Ok(());
        };
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8(output.stdout)?.contains("missing # Errors"));
        let Some(output) = check(&format!("{docs}/// # Errors\n{signature}"))? else {
            return Ok(());
        };
        assert!(output.status.success());
    }
    let Some(output) = check(&format!(
        "{docs}pub fn consume(value: Result<(), Error>) {{}}"
    ))?
    else {
        return Ok(());
    };
    assert!(output.status.success());
    Ok(())
}

#[test]
fn given_non_items_and_private_functions_when_linted_then_ignore() -> Result<(), Box<dyn Error>> {
    let Some(output) = check(
        r####"
//! pub fn module_example() {}
// pub fn comment() {}
/* outer /* nested */ pub fn block_comment() {} */
const TEXT: &str = "pub fn string() {}";
const RAW: &str = r###"pub fn raw_string() {}"###;
pub(crate) fn restricted() {}
fn private() {}
"####,
    )?
    else {
        return Ok(());
    };
    assert!(output.status.success());
    Ok(())
}

#[test]
fn given_fenced_or_detached_headings_when_linted_then_reject() -> Result<(), Box<dyn Error>> {
    for source in [
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn bad() {}",
        "/// # Usage\n/// # Examples\n/// # See also\nfn other() {}\npub fn bad() {}",
    ] {
        let Some(output) = check(source)? else {
            return Ok(());
        };
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stdout)?.contains("missing # Usage, # Examples, # See also")
        );
    }
    Ok(())
}

#[test]
fn given_crate_when_linted_then_all_public_functions_pass() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let Some(output) = run_python(
        Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/lint/check_fn_docs.py"))
            .current_dir(root),
    ) else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
