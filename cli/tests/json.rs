//! What a script or a coding assistant reading `--json` can rely on: stdout is one
//! JSON object, it says what each project wrote or why it failed, and the exit status
//! is the same as without the flag.

use serde_json::Value;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("json-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the scratch directory");
    dir
}

/// Whether the run succeeded, the report on stdout, and stderr.
fn run<S: AsRef<OsStr>>(args: &[S]) -> (bool, Value, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ssconverter-cli")).arg("--json").args(args).output().expect("run ssconverter-cli");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report = serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("stdout is not one JSON object ({e}):\n{stdout}"));
    (output.status.success(), report, String::from_utf8_lossy(&output.stderr).into_owned())
}

fn ringo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/Ringo/Ringo.sspj")
}

#[test]
fn a_conversion_lists_what_it_wrote() {
    let out = scratch("written");
    let (ok, report, stderr) = run(&[ringo().as_os_str(), OsStr::new("-o"), out.as_os_str()]);
    assert!(ok, "the run failed: {report}");
    assert!(stderr.is_empty(), "--json wrote to stderr:\n{stderr}");
    assert_eq!(report["ok"], true);
    assert_eq!(report["ssab_schema"], ssconverter::ssab_schema_version());

    let project = &report["projects"][0];
    assert_eq!(project["ok"], true);
    assert_eq!(project["output_dir"], out.display().to_string());
    let binaries = project["binaries"].as_array().expect("binaries is a list");
    let ssab = binaries.iter().find(|binary| binary["path"] == out.join("Ringo.ssab").display().to_string()).expect("Ringo.ssab is listed");
    assert!(ssab["animations"].as_array().expect("an .ssab lists its animations").iter().any(|name| name == "attack1"), "{ssab}");
    let ssqb = binaries.iter().find(|binary| binary["path"] == out.join("Ringo.ssqb").display().to_string()).expect("Ringo.ssqb is listed");
    assert!(ssqb["sequences"].as_array().is_some_and(|names| !names.is_empty()), "an .ssqb lists its sequences: {ssqb}");
    for binary in binaries {
        assert!(Path::new(binary["path"].as_str().unwrap()).exists(), "{binary} was not written");
    }
    assert_eq!(project["assets"], serde_json::json!([out.join("Ringo.png").display().to_string()]));
}

#[test]
fn a_failure_is_reported_in_the_object() {
    let dir = scratch("broken");
    std::fs::write(dir.join("a.sspj"), "not xml").expect("write a broken project");
    let (ok, report, stderr) = run(&[&dir]);
    assert!(!ok, "the run succeeded");
    assert!(stderr.is_empty(), "--json wrote to stderr:\n{stderr}");
    assert_eq!(report["ok"], false);
    let project = &report["projects"][0];
    assert_eq!(project["ok"], false);
    assert!(project["path"].as_str().unwrap().ends_with("a.sspj"), "{project}");
    assert!(project["error"]["message"].as_str().is_some_and(|message| !message.is_empty()), "{project}");
}

#[test]
fn a_path_that_does_not_exist_is_listed() {
    let dir = scratch("missing");
    let missing = dir.join("missing.sspj");
    let out = dir.join("out");
    let (ok, report, _) = run(&[ringo().as_os_str(), missing.as_os_str(), OsStr::new("-o"), out.as_os_str()]);
    assert!(!ok, "the run succeeded");
    assert_eq!(report["ok"], false);
    assert_eq!(report["missing"], serde_json::json!([missing.display().to_string()]));
    assert_eq!(report["projects"][0]["ok"], true, "the project that does exist was not converted");
}

#[test]
fn a_directory_without_projects_says_so() {
    let dir = scratch("empty");
    let (ok, report, _) = run(&[&dir]);
    assert!(!ok, "the run succeeded");
    assert_eq!(report["ok"], false);
    assert_eq!(report["projects"], serde_json::json!([]));
    assert!(report["error"]["message"].as_str().is_some_and(|message| message.contains("No SpriteStudio project")), "{report}");
}
