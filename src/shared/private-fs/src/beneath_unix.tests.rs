// SPDX-License-Identifier: AGPL-3.0-or-later

//! Unix-only cases of the checked opens: FIFOs, devices, and `mkfifo`.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use nix::sys::stat::Mode;
use nix::unistd::mkfifo;

use crate::beneath_tests::{bounded_in_time, open_in_time, refusal};
use crate::{BeneathRefusal, list_folders_beneath};

fn make_fifo(path: &Path) {
    mkfifo(path, Mode::S_IRWXU).expect("make fifo");
}

#[test]
fn a_fifo_as_the_project_folder_the_file_or_the_middle_folder_is_refused() {
    let root = tempfile::tempdir().expect("root");
    make_fifo(&root.path().join("project"));
    make_fifo(&root.path().join("file.jsonl"));
    fs::create_dir(root.path().join("dir")).expect("folder");
    make_fifo(&root.path().join("dir/.claude"));

    let cases = [
        (&["project", "a.jsonl"][..], BeneathRefusal::WrongKind),
        (&["file.jsonl"], BeneathRefusal::NotRegular),
        (
            &["dir", ".claude", "settings.json"],
            BeneathRefusal::WrongKind,
        ),
    ];
    for (components, expected) in cases {
        let result = open_in_time(root.path(), None, components);
        assert_eq!(refusal(result), expected, "{components:?}");
    }
}

#[test]
fn a_fifo_swapped_in_after_the_listing_is_refused() {
    let root = tempfile::tempdir().expect("root");
    fs::create_dir(root.path().join("project")).expect("folder");
    let (names, _) = list_folders_beneath(root.path(), None).expect("list");
    assert_eq!(names, ["project"]);

    fs::remove_dir(root.path().join("project")).expect("remove");
    make_fifo(&root.path().join("project"));

    assert_eq!(
        refusal(open_in_time(root.path(), None, &["project", "a.jsonl"])),
        BeneathRefusal::WrongKind
    );
}

#[test]
fn a_device_is_refused_without_blocking() {
    assert_eq!(
        refusal(open_in_time(Path::new("/dev"), None, &["zero"])),
        BeneathRefusal::NotRegular
    );
}

#[test]
fn a_fifo_and_a_link_to_dev_zero_return_at_once() {
    let folder = tempfile::tempdir().expect("scratch");
    make_fifo(&folder.path().join("fifo"));
    symlink("/dev/zero", folder.path().join("zero")).expect("link");

    for name in ["fifo", "zero"] {
        let result = bounded_in_time(&folder.path().join(name), &[]);
        assert_eq!(refusal(result), BeneathRefusal::NotRegular);
    }
}

#[test]
fn a_fifo_and_names_that_are_not_allowed_are_left_out_of_the_listing() {
    let root = tempfile::tempdir().expect("root");
    fs::create_dir(root.path().join("one")).expect("folder");
    fs::create_dir(root.path().join("a\\b")).expect("folder with a backslash");
    fs::create_dir(root.path().join("c:d")).expect("folder with a colon");
    make_fifo(&root.path().join("fifo"));

    let (names, _) = list_folders_beneath(root.path(), None).expect("list");

    assert_eq!(names, ["one"]);
}
