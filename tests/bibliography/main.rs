//! Given a small sample tree, when `tools/bibliography.py --check` runs, then each fault is reported.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT_CASE: AtomicUsize = AtomicUsize::new(0);

const WORKS: &str = "[halton1960]\nkind = \"paper\"\nauthors = [\"Halton, J. H.\"]\ntitle = \"T\"\nyear = 1960\nchecked = \"no\"\n";
const FUNCTIONS: &str =
    "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nText.\n\n## beta\n\nText.\n";

/// Make a sample tree and write the generated files. Return its folder.
fn sample(functions: &str, gaps: &str, first: &str, src: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let case = NEXT_CASE.fetch_add(1, Ordering::Relaxed);
    let dir = root.join(format!(
        "target/bibliography-tests/{}-{case}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    for sub in ["src", "docs/bibliography", "docs/methods"] {
        fs::create_dir_all(dir.join(sub)).expect("make folder");
    }
    fs::write(dir.join("src/m.rs"), src).expect("write src");
    fs::write(dir.join("docs/bibliography/works.toml"), WORKS).expect("write works");
    fs::write(dir.join("docs/bibliography/functions.toml"), functions).expect("write functions");
    fs::write(dir.join("docs/bibliography/first-gaps.txt"), first).expect("write first");
    fs::write(dir.join("docs/missing-citations.txt"), gaps).expect("write gaps");
    fs::write(dir.join("docs/methods/m.md"), METHODS).expect("write methods");
    let Some(write) = run(&dir, "--write") else {
        return dir;
    };
    assert!(
        write.status.success(),
        "{}",
        String::from_utf8_lossy(&write.stderr)
    );
    dir
}

fn run(dir: &Path, mode: &str) -> Option<Output> {
    run_from(&PathBuf::from(env!("CARGO_MANIFEST_DIR")), dir, mode)
}

fn run_from(root: &Path, dir: &Path, mode: &str) -> Option<Output> {
    let tools = root.join("tools");
    if !tools.is_dir() {
        println!("bibliography tests skipped: tools/ directory is absent");
        return None;
    }
    let script = tools.join("bibliography.py");
    assert!(script.is_file(), "{} is absent", script.display());
    Some(
        Command::new("python3")
            .arg("-I")
            .arg(script)
            .arg(mode)
            .arg("--root")
            .arg(dir)
            .output()
            .expect("python3 starts"),
    )
}

fn check(dir: &Path) -> (bool, String) {
    let Some(out) = run(dir, "--check") else {
        return (true, "tools/ directory absent; skipped".to_owned());
    };
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

const SRC: &str = "/// Doc.\npub fn alpha() {}\n";
const SRC2: &str = "/// Doc.\npub fn alpha() {}\n/// Doc.\npub fn beta() {}\n";

#[test]
fn given_a_complete_sample_when_checked_then_it_passes() {
    let dir = sample(FUNCTIONS, "", "", SRC);
    let (ok, text) = check(&dir);
    assert!(ok, "{text}");
}

#[test]
fn given_a_new_public_function_with_no_entry_when_checked_then_it_fails_and_names_it() {
    let dir = sample(FUNCTIONS, "", "", SRC);
    fs::write(dir.join("src/m.rs"), SRC2).expect("write src");
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("beta: no entry"), "{text}");
}

#[test]
fn given_an_incomplete_function_not_in_the_gap_list_when_checked_then_it_fails() {
    let functions = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"halton1960\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
    let dir = sample(functions, "", "", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("alpha: is not complete"), "{text}");
}

#[test]
fn given_a_gap_name_not_in_first_gaps_when_checked_then_it_fails() {
    let functions = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"halton1960\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
    let dir = sample(functions, "alpha\tpaper not read\n", "", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(
        text.contains("alpha: gap name is not in docs/bibliography/first-gaps.txt"),
        "{text}"
    );
}

#[test]
fn given_a_gap_name_in_first_gaps_when_checked_then_it_passes() {
    let functions = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"halton1960\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
    let dir = sample(functions, "alpha\tpaper not read\n", "alpha\n", SRC);
    let (ok, text) = check(&dir);
    assert!(ok, "{text}");
}

#[test]
fn given_a_complete_function_in_the_gap_list_when_checked_then_it_fails() {
    let dir = sample(FUNCTIONS, "alpha\tnot needed\n", "alpha\n", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("alpha: is complete"), "{text}");
}

#[test]
fn given_a_name_not_in_src_when_checked_then_it_fails() {
    let functions = format!(
        "{FUNCTIONS}\n[\"gone\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#beta\"\n"
    );
    let dir = sample(&functions, "", "", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("gone: not a public function"), "{text}");
}

#[test]
fn given_a_ref_with_no_work_when_checked_then_it_fails() {
    let functions = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"nobody1900\", locator = \"p. 1\", read = \"direct\", role = \"see-also\" }]\n";
    let dir = sample(functions, "", "", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("ref names no work: nobody1900"), "{text}");
}

#[test]
fn given_a_via_ref_without_via_or_a_missing_heading_when_checked_then_it_fails() {
    let functions = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#nothing\"\nrefs = [{ work = \"halton1960\", locator = \"p. 1\", read = \"via\", role = \"see-also\" }]\n";
    let dir = sample(functions, "", "", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("method heading is missing"), "{text}");
    assert!(text.contains("read via needs `via`"), "{text}");
}

#[test]
fn given_a_direct_ref_without_a_locator_when_checked_then_it_fails() {
    let functions = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"halton1960\", locator = \"missing\", read = \"direct\", role = \"formula\" }]\n";
    let dir = sample(functions, "", "", SRC);
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(text.contains("needs a locator"), "{text}");
}

#[test]
fn given_a_made_file_changed_by_hand_when_checked_then_it_is_written_again() {
    let dir = sample(FUNCTIONS, "", "", SRC);
    fs::write(dir.join("docs/bibliography/works.bib"), "changed\n").expect("write bib");
    let (_, text) = check(&dir);
    assert!(!text.contains("works.bib"), "{text}");
    let bib = fs::read_to_string(dir.join("docs/bibliography/works.bib")).expect("read bib");
    assert_ne!(bib, "changed\n");
}

#[test]
fn given_a_spec_citation_that_says_more_than_the_register_when_checked_then_it_fails() {
    let dir = sample(FUNCTIONS, "", "", SRC);
    fs::create_dir_all(dir.join("spec")).expect("make spec folder");
    fs::write(
        dir.join("spec/a.yaml"),
        "citations:\n  - source: \"Halton (1960)\"\n    work: halton1960\n    locator: \"p. 2\"\n    read: direct\n",
    )
    .expect("write spec");
    let (ok, text) = check(&dir);
    assert!(!ok);
    assert!(
        text.contains("says read: direct, the register says less"),
        "{text}"
    );
}

#[test]
fn given_tools_folder_is_absent_when_run_then_bibliography_check_skips() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/bibliography-no-tools-{}-{}",
        std::process::id(),
        NEXT_CASE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).expect("make root without tools");
    assert!(run_from(&root, &root, "--check").is_none());
}

#[test]
#[should_panic(expected = "bibliography.py is absent")]
fn given_tools_folder_exists_without_script_when_run_then_it_fails() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/bibliography-no-script-{}-{}",
        std::process::id(),
        NEXT_CASE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(root.join("tools")).expect("make tools folder");
    let _ = run_from(&root, &root, "--check");
}
