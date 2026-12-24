// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::mpsc;

use tempfile::TempDir;

use super::*;

const ID: &str = "00000000-0000-4000-8000-000000000001";
const OTHER_ID: &str = "00000000-0000-4000-8000-000000000002";

fn folder_in(parent: &TempDir) -> DocumentFolder {
    DocumentFolder::open(parent.path().join("documents"), |path| {
        panic!("{} is no file", path.display())
    })
    .expect("open")
}

fn names_in(folder: &DocumentFolder) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(&folder.folder)
        .expect("read folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn a_document_reads_back_whole_until_it_is_removed() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);

    folder.write(ID, b"first").expect("write");
    folder.write(ID, b"second, longer").expect("write again");

    assert_eq!(folder.read(ID), Ok(Some(b"second, longer".to_vec())));
    assert_eq!(names_in(&folder), [ID]);
    folder.remove(ID).expect("remove");
    folder.remove(ID).expect("a missing file is no error");
    assert_eq!(folder.read(ID), Ok(None));
}

#[cfg(unix)]
#[test]
fn only_the_owner_reads_the_folder_and_its_files() {
    use std::os::unix::fs::PermissionsExt;
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);

    folder.write(ID, b"x").expect("write");

    let mode = |path: PathBuf| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
    assert_eq!(mode(folder.folder.clone()), 0o700);
    assert_eq!(mode(folder.folder.join(ID)), 0o600);
}

/// A folder in the place of the file makes the last step of the write fail.
#[test]
fn a_write_that_fails_leaves_no_part() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    fs::create_dir(folder.folder.join(ID)).expect("folder in the way");

    assert!(folder.write(ID, b"x").is_err());

    assert_eq!(names_in(&folder), [ID]);
}

#[test]
fn a_folder_in_the_place_of_a_document_reads_as_missing() {
    let parent = TempDir::new().expect("temp");
    let (sender, reported) = mpsc::channel();
    let folder = DocumentFolder::open(parent.path().join("documents"), move |path| {
        sender.send(path.to_path_buf()).expect("report");
    })
    .expect("open");
    let in_the_way = folder.folder.join(ID);
    fs::create_dir(&in_the_way).expect("folder in the way");

    assert_eq!(folder.read(ID), Ok(None));

    assert_eq!(reported.try_iter().collect::<Vec<_>>(), [in_the_way]);
}

#[test]
fn an_id_that_is_no_uuid_reaches_no_file() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    fs::write(parent.path().join("token"), "t").expect("file outside");
    let braced = format!("{{{ID}}}");

    for id in ["../token", "", "plan.md", braced.as_str()] {
        assert!(folder.read(id).is_err(), "{id}");
        assert!(folder.write(id, b"x").is_err(), "{id}");
        assert!(folder.remove(id).is_err(), "{id}");
    }
    assert_eq!(
        fs::read(parent.path().join("token")).expect("still there"),
        b"t"
    );
}

#[test]
fn a_sweep_removes_the_unnamed_and_the_unfinished_files_only() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    folder.write(ID, b"kept").expect("write");
    folder.write(OTHER_ID, b"left").expect("write");
    fs::write(folder.folder.join(format!("{ID}.new")), "part").expect("part");
    fs::write(folder.folder.join("note.txt"), "of a person").expect("foreign");

    let removed = folder.sweep(&HashSet::from([ID.to_owned()]));

    assert_eq!(removed, Ok(2));
    assert_eq!(names_in(&folder), [ID, "note.txt"]);
}
