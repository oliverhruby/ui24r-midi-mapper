//! The real command line: exit codes, messages and what is printed where.
//! Spec: `openspec/specs/headless/spec.md`.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// Run the binary with an isolated settings folder.
fn app(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ui24r-midi-mapper"))
        .env("UI24R_CONFIG_DIR", root)
        .args(args)
        .output()
        .expect("could not start the app")
}

fn write_profile(root: &Path, name: &str, json: &str) {
    let dir = root.join("profiles");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{name}.json")), json).unwrap();
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn unknown_profile() {
    // Scenario: Unknown profile
    let dir = tempfile::tempdir().unwrap();
    write_profile(dir.path(), "a", "{}");
    write_profile(dir.path(), "b", "{}");
    let out = app(dir.path(), &["run", "nosuch"]);
    assert_eq!(out.status.code(), Some(1));
    let err = text(&out.stderr);
    assert!(err.starts_with("error:"), "{err}");
    assert!(err.contains("nosuch") && err.contains("a, b"), "{err}");
    assert_eq!(err.trim().lines().count(), 1, "{err}");
    assert!(out.stdout.is_empty());
}

#[test]
fn damaged_profile_stops_the_run() {
    // Scenario: Damaged profile stops the run
    let dir = tempfile::tempdir().unwrap();
    write_profile(dir.path(), "stage", "{ not json");
    let out = app(dir.path(), &["run", "stage"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("stage"));
    let file = dir.path().join("profiles/stage.json");
    assert_eq!(fs::read_to_string(file).unwrap(), "{ not json");
    assert!(!dir.path().join("profiles/stage.json.bak").exists());
}

#[test]
fn omitted_profile_name_uses_the_last_used_one() {
    // Scenario: Omitted profile name uses the last used one
    let dir = tempfile::tempdir().unwrap();
    write_profile(dir.path(), "stage", "{}"); // no mixer address, so it stops at once
    fs::write(dir.path().join("last-profile"), "stage").unwrap();
    let out = app(dir.path(), &["run"]);
    assert_eq!(out.status.code(), Some(1));
    let err = text(&out.stderr);
    assert!(
        err.contains("\"stage\"") && err.contains("no mixer address"),
        "{err}"
    );
}

#[test]
fn profiles_command_lists_names() {
    // Scenario: Profiles command lists names
    let dir = tempfile::tempdir().unwrap();
    write_profile(dir.path(), "a", "{}");
    write_profile(dir.path(), "b", "{}");
    fs::write(dir.path().join("last-profile"), "b").unwrap();
    let out = app(dir.path(), &["profiles"]);
    assert!(out.status.success());
    let stdout = text(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(lines.contains(&"  a"), "{stdout}");
    assert!(lines.contains(&"* b"), "{stdout}");
}
