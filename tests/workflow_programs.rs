//! Release workflows run to their end: each program a job calls is installed earlier in the same
//! job, and each `LIB_` name that is used is defined. The workflow text is read at run time; the
//! crate file has no `.github/` folder, and then the test prints a message and passes.

use std::fs;
use std::path::PathBuf;

/// Split the text into jobs: a job starts at a line with exactly two spaces, a name and a colon.
fn jobs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let start = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':');
        if start || out.is_empty() {
            out.push(String::new());
        }
        if let Some(job) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

/// Byte offset of the first line that runs `word` as a command (after optional `run:`, `-`, `sudo`).
fn first_call(job: &str, word: &str) -> Option<usize> {
    let mut pos = 0;
    for line in job.split_inclusive('\n') {
        let t = line.trim_start().trim_start_matches("- ").trim_start();
        let t = t.trim_start_matches("run:").trim_start();
        let t = t.trim_start_matches("sudo ").trim_start();
        if let Some(w) = t.split_whitespace().next() {
            let is_cmd = w == word
                || (word == "pytest" && t.contains("-m pytest") && !t.contains("pip install"));
            if is_cmd {
                return Some(pos);
            }
        }
        pos += line.len();
    }
    None
}

/// Names `LIB_X` used with `$`, `${` or `$env:` and not defined as `LIB_X:` or `LIB_X=`.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(off) = text[i..].find("LIB_") {
        let s = i + off;
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        let before = &text[..s];
        if before.ends_with('$') || before.ends_with("${") || before.ends_with("$env:") {
            let name = text[s..e].to_string();
            if !used.contains(&name) {
                used.push(name);
            }
        }
        i = e;
    }
    used.into_iter()
        .filter(|n| !text.contains(&format!("\n  {n}:")) && !text.contains(&format!("{n}=")))
        .collect()
}

/// All faults of one workflow text, each as a message that names the fault.
fn faults(name: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for n in undefined_lib_names(text) {
        out.push(format!("{name}: {n} is used and not defined"));
    }
    for job in jobs(text) {
        let head = job.lines().next().unwrap_or("").trim().to_string();
        if let Some(at) = first_call(&job, "cpanm") {
            let before = &job[..at];
            if !(before.contains("cpanminus")
                && before.contains("PERL5LIB=")
                && before.contains("GITHUB_ENV"))
            {
                out.push(format!(
                    "{name} {head} calls cpanm with no earlier install and PERL5LIB"
                ));
            }
        }
        if let Some(at) = first_call(&job, "pytest") {
            let before = &job[..at];
            if !before
                .lines()
                .any(|l| l.contains("pip install") && l.contains("pytest"))
            {
                out.push(format!(
                    "{name} {head} calls pytest with no earlier install"
                ));
            }
        }
        for w in ["javac", "java", "mvn"] {
            if let Some(at) = first_call(&job, w) {
                if !job[..at].contains("actions/setup-java@") {
                    out.push(format!(
                        "{name} {head} calls {w} with no earlier setup-java"
                    ));
                }
            }
        }
    }
    out
}

fn workflow_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here (crate file); the check is skipped");
        None
    }
}

#[test]
fn every_workflow_installs_what_it_calls() {
    let Some(dir) = workflow_dir() else { return };
    let mut all = Vec::new();
    let mut seen = 0;
    for entry in fs::read_dir(&dir).expect("workflow folder is readable") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("workflow is readable");
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?")
            .to_string();
        all.extend(faults(&name, &text));
        seen += 1;
    }
    assert!(seen >= 5, "expected the workflow files, found {seen}");
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn maven_has_no_machine_java_search() {
    let Some(dir) = workflow_dir() else { return };
    let text = fs::read_to_string(dir.join("maven.yml")).expect("maven.yml is readable");
    assert!(
        !text.contains("JAVA_HOME_"),
        "maven.yml names a JAVA_HOME_ variable"
    );
    assert!(text.contains("java-version: '25'"));
}

#[test]
fn undefined_lib_name_is_named() {
    let bad = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let f = faults("bad.yml", bad);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("LIB_B"));
}

#[test]
fn cpanm_without_install_fails() {
    let bad = "jobs:\n  j:\n    steps:\n      - run: |\n          cpanm --notest X\n";
    assert!(faults("bad.yml", bad).iter().any(|m| m.contains("cpanm")));
    let ok = "jobs:\n  j:\n    steps:\n      - name: Install cpanm\n        run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: |\n          cpanm --notest X\n";
    let f = faults("ok.yml", ok);
    assert_eq!(f, Vec::<String>::new());
}

#[test]
fn java_without_setup_fails() {
    let bad = "jobs:\n  j:\n    steps:\n      - run: |\n          mvn -B package\n";
    assert!(faults("bad.yml", bad).iter().any(|m| m.contains("mvn")));
}

#[test]
fn pytest_without_install_fails() {
    let bad = "jobs:\n  j:\n    steps:\n      - run: |\n          python -m pytest -q\n";
    assert!(faults("bad.yml", bad).iter().any(|m| m.contains("pytest")));
}
