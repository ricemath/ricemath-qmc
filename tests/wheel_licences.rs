//! Each step that runs `maturin build` stages the licence files first, and each job that builds
//! wheels checks them before the upload. The workflow text is read from disk; a changed copy of the
//! text must be refused by the same rules.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn workflow_text() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    fs::read_to_string(path).expect("wheels.yml is readable")
}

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
        let is_job_start = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':');
        if is_job_start || out.is_empty() {
            out.push(String::new());
        }
        if let Some(job) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

/// Split a job into steps: a step starts at a line with six spaces and a dash.
fn steps(job: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in job.lines() {
        if line.starts_with("      - ") || out.is_empty() {
            out.push(String::new());
        }
        if let Some(step) = out.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    out
}

/// Return the reasons why the text breaks the licence rules; an empty list means it keeps them.
fn violations(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for job in jobs(text) {
        let job_name = job.lines().next().unwrap_or("").trim().to_string();
        for step in steps(&job) {
            if let Some(build_at) = step.find("maturin build") {
                match step.find(STAGE) {
                    Some(stage_at) if stage_at < build_at => {}
                    _ => found.push(format!(
                        "{job_name}: a step runs maturin build without {STAGE} before it"
                    )),
                }
            }
        }
        if let Some(build_at) = job.find("maturin build") {
            match job.find(CHECK) {
                Some(check_at) if check_at > build_at => {}
                _ => found.push(format!(
                    "{job_name}: a wheel job has no {CHECK} after maturin build"
                )),
            }
        }
    }
    found
}

#[test]
fn real_workflow_stages_and_checks_every_wheel_build() {
    let found = violations(&workflow_text());
    assert!(
        found.is_empty(),
        "wheels.yml breaks the licence rules: {found:?}"
    );
}

#[test]
fn the_rules_see_every_wheel_job() {
    let text = workflow_text();
    let builds = jobs(&text)
        .iter()
        .filter(|job| job.contains("maturin build"))
        .count();
    assert_eq!(
        builds, 2,
        "the wheels and freethreaded jobs both run maturin build"
    );
    let stages = text.matches(&format!("bash {STAGE}")).count();
    assert_eq!(
        stages, 3,
        "one stage call per maturin build step: Linux container, macOS and Windows, free-threaded"
    );
}

#[test]
fn a_step_without_stage_call_is_refused() {
    let text = workflow_text().replace(&format!("bash {STAGE}\n"), "");
    let found = violations(&text);
    assert!(!found.is_empty(), "removing the stage call must be refused");
    assert!(found.iter().all(|line| line.contains(STAGE)));
}

#[test]
fn a_changed_copy_of_the_stage_call_is_refused() {
    let text = workflow_text().replace(&format!("bash {STAGE}"), "echo staged");
    let found = violations(&text);
    assert!(!found.is_empty(), "a changed stage line must be refused");
}

#[test]
fn a_wheel_job_without_check_is_refused() {
    let text = workflow_text().replace(&format!("python -I {CHECK} wheelhouse"), "echo checked");
    let found = violations(&text);
    assert!(
        found.iter().any(|line| line.contains(CHECK)),
        "missing check must be refused: {found:?}"
    );
}

#[test]
fn stage_call_after_the_build_is_refused() {
    // Move the free-threaded stage call (the last one) to after its maturin build.
    let text = workflow_text();
    let line = format!("          bash {STAGE}\n");
    let at = text.rfind(&line).expect("free-threaded stage call exists");
    let mut moved = text.clone();
    moved.replace_range(at..at + line.len(), "");
    let marker = "--out ../wheelhouse)\n";
    let late = moved.replacen(marker, &format!("{marker}{line}"), 1);
    assert!(
        !violations(&late).is_empty(),
        "a stage call after maturin build must be refused"
    );
}
