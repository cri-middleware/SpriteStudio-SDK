//! What a script driving the CLI can rely on: the run fails when any path or
//! project does, and stderr names every one of them.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the scratch directory");
    dir
}

/// Whether the run succeeded, and its stderr.
fn run<S: AsRef<OsStr>>(args: &[S]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ssconverter-cli")).args(args).output().expect("run ssconverter-cli");
    (output.status.success(), String::from_utf8_lossy(&output.stderr).into_owned())
}

/// A path that does not exist fails the run rather than being skipped.
#[test]
fn a_path_that_does_not_exist_fails_the_run() {
    let dir = scratch("missing");
    let ringo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/Ringo/Ringo.sspj");
    let missing = dir.join("missing.sspj");
    let out = dir.join("out");
    let (ok, stderr) = run(&[ringo.as_os_str(), missing.as_os_str(), OsStr::new("-o"), out.as_os_str()]);
    assert!(!ok, "the run succeeded");
    assert!(stderr.contains(&*missing.to_string_lossy()), "stderr does not name the missing path:\n{stderr}");
    assert!(out.join("Ringo.ssab").exists(), "the project that does exist was not converted");
}

/// The first failure does not end the run, so every one is reported.
#[test]
fn every_project_that_fails_is_reported() {
    let dir = scratch("broken");
    for name in ["a.sspj", "b.sspj"] {
        std::fs::write(dir.join(name), "not xml").expect("write a broken project");
    }
    let (ok, stderr) = run(&[&dir]);
    assert!(!ok, "the run succeeded");
    for name in ["a.sspj", "b.sspj"] {
        assert!(stderr.contains(name), "stderr does not name {name}:\n{stderr}");
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create a directory");
    for entry in std::fs::read_dir(from).expect("read the fixture") {
        let path = entry.expect("read an entry").path();
        let dest = to.join(path.file_name().expect("a file name"));
        if path.is_dir() {
            copy_dir(&path, &dest);
        } else {
            std::fs::copy(&path, &dest).expect("copy a file");
        }
    }
}

/// A problem is a warning, not a failure: it is named on stderr and the run succeeds.
#[test]
fn a_problem_warns_without_failing_the_run() {
    let dir = scratch("problem");
    let project = dir.join("allPartsV7");
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/allPartsV7"), &project);
    let ssae = project.join("text.ssae");
    let authored = std::fs::read_to_string(&ssae).expect("read the pack");
    std::fs::write(&ssae, authored.replacen("<textMask>0</textMask>", "<textMask>1</textMask>", 1)).expect("write the pack");
    let out = dir.join("out");
    let (ok, stderr) = run(&[project.join("allPartsV7.sspj").as_os_str(), OsStr::new("-o"), out.as_os_str()]);
    assert!(ok, "a warning failed the run:\n{stderr}");
    assert!(stderr.contains("[text-mask] text: part \"text_2\""), "stderr does not name the problem:\n{stderr}");
    assert!(out.join("text.ssab").exists(), "the pack was not written");
}
