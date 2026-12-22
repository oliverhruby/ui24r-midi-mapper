//! Keeps the specs and the tests honest.
//!
//! Every `#### Scenario:` in `openspec/specs/*/spec.md` must have a test marked with
//! the same name in a `// Scenario: <name>` comment, unless the scenario ends in `[manual]`.
//! And every such comment must point at a scenario that exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn files_with_extension(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_with_extension(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

fn read_all(dirs: &[PathBuf], ext: &str) -> String {
    let mut files = Vec::new();
    for dir in dirs {
        files_with_extension(dir, ext, &mut files);
    }
    files
        .iter()
        .map(|f| fs::read_to_string(f).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn specs_and_tests_agree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let specs = read_all(&[root.join("openspec/specs")], "md");
    let code = read_all(&[root.join("src"), root.join("tests")], "rs");

    let mut automated = BTreeSet::new();
    let mut all = BTreeSet::new();
    for line in specs.lines() {
        if let Some(name) = line.strip_prefix("#### Scenario: ") {
            let name = name.trim();
            all.insert(name.trim_end_matches("[manual]").trim().to_string());
            if !name.ends_with("[manual]") {
                assert!(
                    automated.insert(name.to_string()),
                    "duplicate scenario: {name}"
                );
            }
        }
    }
    assert!(
        !all.is_empty(),
        "no scenarios found; is the spec folder missing?"
    );

    let tested: BTreeSet<String> = code
        .lines()
        .filter_map(|l| l.trim().strip_prefix("// Scenario: "))
        .map(|n| n.trim().to_string())
        .collect();

    let untested: Vec<_> = automated.difference(&tested).collect();
    assert!(
        untested.is_empty(),
        "scenarios without a test: {untested:#?}"
    );

    let unknown: Vec<_> = tested.difference(&all).collect();
    assert!(
        unknown.is_empty(),
        "tests for scenarios not in any spec: {unknown:#?}"
    );
}
