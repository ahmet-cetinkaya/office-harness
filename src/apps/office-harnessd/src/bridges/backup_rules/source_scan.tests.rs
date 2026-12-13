// SPDX-License-Identifier: AGPL-3.0-or-later

//! The check of an import file opens, lists, and contacts no path (FR-003,
//! plan D7). The scan reads the non-test sources of the backup module and of
//! these rules and fails on a call that touches the file system.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN_PATTERNS: [&str; 14] = [
    "std::fs",
    "tokio::fs",
    "File::open",
    "File::create",
    "OpenOptions",
    "read_dir",
    ".metadata(",
    "symlink_metadata",
    ".is_dir(",
    ".is_file(",
    ".exists(",
    "try_exists",
    "canonicalize",
    "template_rule_errors",
];
const TEST_SOURCE_SUFFIX: &str = ".tests.rs";
const TEST_FOLDER: &str = "tests";

/// The forbidden patterns that a source text holds.
fn forbidden_patterns_in(source: &str) -> Vec<&'static str> {
    FORBIDDEN_PATTERNS
        .into_iter()
        .filter(|pattern| source.contains(pattern))
        .collect()
}

fn non_test_sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("the folder reads") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            if name != TEST_FOLDER {
                non_test_sources(&path, found);
            }
        } else if Path::new(name)
            .extension()
            .is_some_and(|extension| extension == "rs")
            && !name.ends_with(TEST_SOURCE_SUFFIX)
        {
            found.push(path);
        }
    }
}

#[test]
fn the_backup_module_and_its_office_rules_touch_no_path() {
    let host = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = Vec::new();
    non_test_sources(&host.join("../../modules/backup"), &mut sources);
    non_test_sources(&host.join("src/bridges/backup_rules"), &mut sources);
    assert!(
        sources.len() > 20,
        "the scan found only {} sources",
        sources.len()
    );

    for source in sources {
        let text = fs::read_to_string(&source).expect("the source reads");
        let hits = forbidden_patterns_in(&text);
        assert!(hits.is_empty(), "{} holds {hits:?}", source.display());
    }
}

#[test]
fn the_scan_fails_on_a_planted_file_system_call() {
    let planted = "fn bad() { let _ = std::fs::read(\"x\"); }";

    assert_eq!(forbidden_patterns_in(planted), ["std::fs"]);
}

#[test]
fn the_scan_fails_on_a_planted_try_exists_call() {
    let planted = "async fn bad(path: &Path) -> bool { path.try_exists().unwrap_or(false) }";

    assert_eq!(forbidden_patterns_in(planted), ["try_exists"]);
}

#[test]
fn the_scan_ignores_a_bare_word_in_a_name_or_a_comment() {
    let harmless = "// the folder exists elsewhere\nfn folder_exists_note() {}";

    assert!(
        forbidden_patterns_in(harmless).is_empty(),
        "a bare word was a hit"
    );
}
