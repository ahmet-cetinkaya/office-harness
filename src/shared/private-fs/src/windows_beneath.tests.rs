// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::beneath_tests::{LIMIT, open_in_time, run_cmd};
use crate::open_regular_bounded;

use super::final_path;

fn project_with_record() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().expect("root");
    let record = root.path().join("project").join("a.jsonl");
    fs::create_dir(root.path().join("project")).expect("folder");
    fs::write(&record, "line\n").expect("record");
    (root, record)
}

#[test]
fn a_second_writer_appends_renames_and_deletes_while_the_file_is_held() {
    let (root, record) = project_with_record();
    let held = open_in_time(root.path(), None, &["project", "a.jsonl"]).expect("open");

    let mut writer = OpenOptions::new()
        .append(true)
        .open(&record)
        .expect("append open");
    writer.write_all(b"more\n").expect("append");
    let renamed = record.with_file_name("b.jsonl");
    fs::rename(&record, &renamed).expect("rename");
    fs::remove_file(&renamed).expect("delete");

    drop(held);
}

#[test]
fn a_rename_of_the_held_project_folder_fails_during_the_read_and_succeeds_after() {
    let (root, _) = project_with_record();
    let folder = root.path().join("project");
    let held = open_in_time(root.path(), None, &["project", "a.jsonl"]).expect("open");

    assert!(fs::rename(&folder, root.path().join("moved")).is_err());
    drop(held);
    assert!(fs::rename(&folder, root.path().join("moved")).is_ok());
}

#[test]
fn a_root_through_a_short_name_or_a_subst_drive_gives_the_same_final_path() {
    let (root, record) = project_with_record();
    let direct = open_in_time(root.path(), None, &["project", "a.jsonl"]).expect("direct");
    let expected = final_path(&direct.file).expect("final path");

    let short = short_name(root.path());
    let through_short = open_in_time(&short, None, &["project", "a.jsonl"]).expect("short");
    assert_eq!(final_path(&through_short.file), Some(expected.clone()));

    let drive = free_drive_letter();
    assert!(run_cmd(&["subst", &drive, &root.path().to_string_lossy()]));
    let through_drive = open_in_time(
        Path::new(&format!("{drive}\\")),
        None,
        &["project", "a.jsonl"],
    );
    run_cmd(&["subst", &drive, "/d"]);
    assert_eq!(
        final_path(&through_drive.expect("subst").file),
        Some(expected)
    );
    assert!(record.exists());
}

#[test]
fn a_component_in_another_case_opens_on_every_open() {
    let (root, _) = project_with_record();

    for _ in 0..2 {
        let opened = open_in_time(root.path(), None, &["PROJECT", "A.JSONL"]).expect("open");
        assert_eq!(opened.len, 5);
    }
}

#[test]
fn a_component_by_its_short_name_is_refused() {
    let (root, _) = project_with_record();
    let long = root.path().join("a long folder name");
    fs::create_dir(&long).expect("folder");
    fs::write(long.join("a.jsonl"), "line\n").expect("record");
    let short = short_name(&long);
    let short_component = short
        .file_name()
        .and_then(|name| name.to_str())
        .expect("short component");
    if short_component == "a long folder name" {
        // 8.3 names are off on this volume.
        return;
    }

    let refused = open_in_time(root.path(), None, &[short_component, "a.jsonl"]);

    assert!(matches!(
        refused,
        Err(crate::BeneathRefusal::FinalPathUnverified)
    ));
}

fn short_name(path: &Path) -> PathBuf {
    // `raw_arg` hands cmd one unquoted command line, as `for` needs.
    let output = Command::new("cmd")
        .raw_arg(format!(
            "/c for %I in (\"{}\") do @echo %~sI",
            path.display()
        ))
        .output()
        .expect("short name");
    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
}

fn free_drive_letter() -> String {
    ('P'..='Z')
        .map(|letter| format!("{letter}:"))
        .find(|drive| !Path::new(&format!("{drive}\\")).exists())
        .expect("a free drive letter")
}

mod bounded {
    use super::*;

    #[test]
    fn a_second_writer_replaces_the_file_by_rename_while_it_is_held() {
        let folder = tempfile::tempdir().expect("scratch");
        let file = folder.path().join("settings.json");
        fs::write(&file, "{}").expect("file");
        let held = open_regular_bounded(&file, LIMIT, &[]).expect("open");

        let replacement = folder.path().join("settings.json.new");
        fs::write(&replacement, "{\"a\":1}").expect("replacement");
        assert!(fs::rename(&replacement, &file).is_ok());

        drop(held);
    }
}
