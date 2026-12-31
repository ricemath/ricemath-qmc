//! Regression tests for isolated package testing and propagation of cargo failures.

#[cfg(unix)]
mod unix {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::process::{Command, Output};

    // A fake cargo checks the orchestration; the gate also runs the real crate tests.
    const CARGO: &str = r##"#!/bin/bash
set -euo pipefail
case "$1" in
package)
  target=''
  patch=''
  offline=false
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --target-dir) target="$2"; shift ;;
      --config) patch="$2"; shift ;;
      --offline) offline=true ;;
    esac
    shift
  done
  [ "$offline" = true ]
  [ -n "$target" ]
  [ -n "$patch" ]
  mkdir -p "$target/package"
  python3 -I -c 'import io,sys,tarfile
with tarfile.open(sys.argv[1], "w:gz") as archive:
    entry = tarfile.TarInfo("ricemath-qmc-test/Cargo.toml")
    data = b"# package test\n"
    entry.size = len(data)
    archive.addfile(entry, io.BytesIO(data))' "$target/package/ricemath-qmc-test.crate"
  ;;
test)
  [ "$PWD" != "$QMC_TEST_REPO" ]
  for folder in tools .github vendor docs; do [ ! -e "$folder" ]; done
  [ -f Cargo.toml ]
  for tool in python3 node git; do
    if "$tool" --version; then exit 10; fi
  done
  mode=std
  patch=''
  offline=false
  locked=false
  jobs=''
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --no-default-features) mode=no_std ;;
      --config) patch="$2"; shift ;;
      --offline) offline=true ;;
      --locked) locked=true ;;
      -j) jobs="$2"; shift ;;
    esac
    shift
  done
  [ "$offline" = true ] && [ "$locked" = true ] && [ "$jobs" = 2 ]
  dependency="${patch#*=\'}"
  dependency="${dependency%\'}"
  [ -f "$dependency/checked-dependency" ]
  [ "$dependency" != "$QMC_TEST_REPO/vendor/generated/num-core" ]
  if [ "$QMC_TEST_FAIL" = "$mode" ]; then
    echo "intentional $mode cargo failure" >&2
    exit 23
  fi
  echo "isolated $mode test passed"
  if [ "$QMC_TEST_FAIL" != empty ]; then echo 'test result: ok. 1 passed'; fi
  ;;
*) exit 11 ;;
esac
"##;

    fn run(name: &str, fail_mode: &str) -> Option<Output> {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        if !repo.join("tools").is_dir() {
            println!("skipped: tools/ is absent in the crate package");
            return None;
        }
        let script = fs::read(repo.join("tools/package_test.sh")).unwrap();
        let root = std::env::temp_dir().join(format!(
            "qmc_package_regression_{name}_{}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("vendor/generated/num-core")).unwrap();
        fs::write(root.join("package_test.sh"), script).unwrap();
        fs::write(
            root.join("vendor/generated/num-core/checked-dependency"),
            "",
        )
        .unwrap();
        let cargo = root.join("bin/cargo");
        fs::write(&cargo, CARGO).unwrap();
        fs::set_permissions(cargo, fs::Permissions::from_mode(0o755)).unwrap();
        let mut paths = vec![root.join("bin")];
        paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let output = Command::new("bash")
            .arg("package_test.sh")
            .current_dir(&root)
            .env("PATH", std::env::join_paths(paths).unwrap())
            .env("QMC_TEST_REPO", &root)
            .env("QMC_TEST_FAIL", fail_mode)
            .output()
            .unwrap();
        fs::remove_dir_all(root).unwrap();
        Some(output)
    }

    #[test]
    fn unpacked_tests_are_isolated_and_cover_both_feature_modes() {
        let Some(output) = run("success", "none") else {
            return;
        };
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("isolated std test passed"), "{text}");
        assert!(text.contains("isolated no_std test passed"), "{text}");
    }

    #[test]
    fn cargo_failures_fail_the_package_step_with_diagnostics() {
        for mode in ["std", "no_std"] {
            let Some(output) = run(mode, mode) else {
                return;
            };
            assert!(!output.status.success());
            let text = String::from_utf8(output.stderr).unwrap();
            assert!(text.contains(&format!("intentional {mode} cargo failure")));
            assert!(text.contains("cargo test failed in the unpacked package"));
        }
    }

    #[test]
    fn an_empty_test_run_fails_the_package_step() {
        let Some(output) = run("empty", "empty") else {
            return;
        };
        assert!(!output.status.success());
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(text.contains("no test ran (std)"));
    }
}
