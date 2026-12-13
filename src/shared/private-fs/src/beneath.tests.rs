// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tests of the checked opens that run on both systems. FIFO, device, and
//! `mkfifo` cases live in `beneath_unix.tests.rs`.

use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::{
    BeneathRefusal, FileIdentity, OpenedFile, file_identity, list_folders_beneath, open_beneath,
    open_regular_bounded,
};

const OPEN_TIMEOUT: Duration = Duration::from_secs(1);
pub(crate) const LIMIT: u64 = 1024;
const OVER_LIMIT_BYTES: usize = 2 * 1024 * 1024;

/// Runs the open on its own thread, so a blocking open fails the test instead
/// of hanging it.
pub(crate) fn within_timeout<T: Send + 'static>(open: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(open());
    });
    receiver
        .recv_timeout(OPEN_TIMEOUT)
        .expect("the open blocked or did not return within one second")
}

pub(crate) fn open_in_time(
    root: &Path,
    expected_root: Option<FileIdentity>,
    components: &[&str],
) -> Result<OpenedFile, BeneathRefusal> {
    let root = root.to_path_buf();
    let components: Vec<String> = components.iter().map(|part| (*part).to_owned()).collect();
    within_timeout(move || {
        let parts: Vec<&str> = components.iter().map(String::as_str).collect();
        open_beneath(&root, expected_root, &parts, LIMIT)
    })
}

pub(crate) fn bounded_in_time(
    path: &Path,
    refused: &[FileIdentity],
) -> Result<OpenedFile, BeneathRefusal> {
    let (path, refused) = (path.to_path_buf(), refused.to_vec());
    within_timeout(move || open_regular_bounded(&path, LIMIT, &refused))
}

pub(crate) fn refusal(result: Result<OpenedFile, BeneathRefusal>) -> BeneathRefusal {
    result.expect_err("the open must be refused")
}

/// A symbolic link to a folder on Unix, a junction on Windows (no privilege
/// needed there).
#[cfg(unix)]
pub(crate) fn link_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).expect("link folder");
}

#[cfg(windows)]
pub(crate) fn link_dir(target: &Path, link: &Path) {
    assert!(run_cmd(&[
        "mklink",
        "/J",
        &link.to_string_lossy(),
        &target.to_string_lossy(),
    ]));
}

#[cfg(unix)]
pub(crate) fn link_file(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).expect("link file");
}

#[cfg(windows)]
pub(crate) fn link_file(target: &Path, link: &Path) {
    std::os::windows::fs::symlink_file(target, link).expect("link file");
}

#[cfg(windows)]
pub(crate) fn run_cmd(arguments: &[&str]) -> bool {
    std::process::Command::new("cmd")
        .arg("/c")
        .args(arguments)
        .status()
        .is_ok_and(|status| status.success())
}

mod open_beneath_checks {
    use super::*;

    #[test]
    fn a_plain_file_opens_and_gives_its_identities() {
        let root = tempfile::tempdir().expect("root");
        fs::create_dir(root.path().join("project")).expect("folder");
        fs::write(root.path().join("project").join("a.jsonl"), "line\n").expect("file");

        let mut opened = open_in_time(root.path(), None, &["project", "a.jsonl"]).expect("open");

        assert_eq!(opened.len, 5);
        assert_eq!(opened.read_bounded(0).expect("read"), b"line\n");
        assert_eq!(
            opened.root_identity,
            Some(file_identity(root.path()).expect("root identity"))
        );
        assert_eq!(
            opened.identity,
            file_identity(&root.path().join("project").join("a.jsonl")).expect("identity")
        );
    }

    #[test]
    fn a_bad_component_is_refused_before_any_open() {
        let missing_root = Path::new("nonexistent-root-for-refusal-test");
        for bad in [
            "",
            ".",
            "..",
            "a/b",
            "a\\b",
            "a\0b",
            "c:file",
            "file:stream",
            ":",
        ] {
            let result = open_beneath(missing_root, None, &["ok", bad], LIMIT);
            assert_eq!(refusal(result), BeneathRefusal::InvalidComponent, "{bad:?}");
        }
    }

    #[test]
    fn an_empty_component_list_is_refused() {
        let root = tempfile::tempdir().expect("root");
        let result = open_beneath(root.path(), None, &[], LIMIT);
        assert_eq!(refusal(result), BeneathRefusal::InvalidComponent);
    }

    #[test]
    fn a_missing_component_is_not_found() {
        let root = tempfile::tempdir().expect("root");
        fs::create_dir(root.path().join("project")).expect("folder");
        assert_eq!(
            refusal(open_in_time(root.path(), None, &["project", "none.jsonl"])),
            BeneathRefusal::NotFound
        );
        assert_eq!(
            refusal(open_in_time(root.path(), None, &["none", "a.jsonl"])),
            BeneathRefusal::NotFound
        );
    }

    #[test]
    fn a_missing_root_opens_later_and_is_pinned_then() {
        let parent = tempfile::tempdir().expect("parent");
        let root = parent.path().join("projects");
        assert_eq!(
            refusal(open_in_time(&root, None, &["p", "a.jsonl"])),
            BeneathRefusal::NotFound
        );

        fs::create_dir_all(root.join("p")).expect("folder");
        fs::write(root.join("p").join("a.jsonl"), "x").expect("file");
        let first = open_in_time(&root, None, &["p", "a.jsonl"]).expect("first open");
        let pin = first.root_identity;

        assert!(pin.is_some());
        assert!(open_in_time(&root, pin, &["p", "a.jsonl"]).is_ok());
    }

    #[test]
    fn a_pinned_root_swapped_for_another_folder_is_refused() {
        let parent = tempfile::tempdir().expect("parent");
        let root = parent.path().join("projects");
        fs::create_dir_all(root.join("p")).expect("folder");
        fs::write(root.join("p").join("a.jsonl"), "x").expect("file");
        let pin = open_in_time(&root, None, &["p", "a.jsonl"])
            .expect("first open")
            .root_identity;

        fs::rename(&root, parent.path().join("moved")).expect("move away");
        fs::create_dir_all(root.join("p")).expect("replacement");
        fs::write(root.join("p").join("a.jsonl"), "x").expect("file");

        assert_eq!(
            refusal(open_in_time(&root, pin, &["p", "a.jsonl"])),
            BeneathRefusal::RootChanged
        );
        assert_eq!(
            list_folders_beneath(&root, pin).expect_err("listing"),
            BeneathRefusal::RootChanged
        );
    }

    #[test]
    fn a_link_at_the_root_is_followed_and_pinned() {
        let parent = tempfile::tempdir().expect("parent");
        let real = parent.path().join("real");
        fs::create_dir_all(real.join("p")).expect("folder");
        fs::write(real.join("p").join("a.jsonl"), "x").expect("file");
        let linked = parent.path().join("projects");
        link_dir(&real, &linked);

        let opened = open_in_time(&linked, None, &["p", "a.jsonl"]).expect("open");

        assert_eq!(
            opened.root_identity,
            Some(file_identity(&real).expect("real identity"))
        );
        assert!(open_in_time(&linked, opened.root_identity, &["p", "a.jsonl"]).is_ok());
    }

    #[test]
    fn a_link_as_the_file_or_the_project_folder_is_refused() {
        let root = tempfile::tempdir().expect("root");
        let outside = tempfile::tempdir().expect("outside");
        fs::write(outside.path().join("a.jsonl"), "x").expect("outside file");
        fs::create_dir(root.path().join("real")).expect("folder");
        link_dir(outside.path(), &root.path().join("linked"));
        link_file(
            &outside.path().join("a.jsonl"),
            &root.path().join("real").join("a.jsonl"),
        );

        assert_eq!(
            refusal(open_in_time(root.path(), None, &["real", "a.jsonl"])),
            BeneathRefusal::Link
        );
        assert!(matches!(
            refusal(open_in_time(root.path(), None, &["linked", "a.jsonl"])),
            BeneathRefusal::WrongKind | BeneathRefusal::Link
        ));
    }

    #[test]
    fn a_link_swapped_in_after_the_listing_is_refused() {
        let root = tempfile::tempdir().expect("root");
        let outside = tempfile::tempdir().expect("outside");
        fs::write(outside.path().join("a.jsonl"), "x").expect("outside file");
        fs::create_dir(root.path().join("project")).expect("folder");
        let (names, _) = list_folders_beneath(root.path(), None).expect("list");
        assert_eq!(names, ["project"]);

        fs::remove_dir(root.path().join("project")).expect("remove");
        link_dir(outside.path(), &root.path().join("project"));

        assert!(matches!(
            refusal(open_in_time(root.path(), None, &["project", "a.jsonl"])),
            BeneathRefusal::WrongKind | BeneathRefusal::Link
        ));
    }

    #[test]
    fn a_second_hard_link_is_refused_also_to_a_file_outside_the_tree() {
        let root = tempfile::tempdir().expect("root");
        let outside = tempfile::tempdir().expect("outside");
        let folder = root.path().join("p");
        fs::create_dir(&folder).expect("folder");
        fs::write(folder.join("a.jsonl"), "x").expect("file");
        fs::hard_link(folder.join("a.jsonl"), folder.join("b.jsonl")).expect("link");
        fs::write(outside.path().join("secret"), "s").expect("outside file");
        fs::hard_link(outside.path().join("secret"), folder.join("c.jsonl")).expect("link");

        for name in ["a.jsonl", "b.jsonl", "c.jsonl"] {
            assert_eq!(
                refusal(open_in_time(root.path(), None, &["p", name])),
                BeneathRefusal::HardLinked
            );
        }
    }

    #[test]
    fn a_folder_in_place_of_the_file_is_refused() {
        let root = tempfile::tempdir().expect("root");
        fs::create_dir_all(root.path().join("p").join("a.jsonl")).expect("folder");
        assert_eq!(
            refusal(open_in_time(root.path(), None, &["p", "a.jsonl"])),
            BeneathRefusal::NotRegular
        );
    }

    #[test]
    fn the_read_stops_at_max_bytes_and_continues_from_a_position() {
        let root = tempfile::tempdir().expect("root");
        fs::write(root.path().join("a.jsonl"), vec![b'x'; 3000]).expect("file");

        let mut opened = open_in_time(root.path(), None, &["a.jsonl"]).expect("open");

        assert_eq!(opened.len, 3000);
        assert_eq!(opened.read_bounded(0).expect("first").len(), 1024);
        assert_eq!(opened.read_bounded(2048).expect("tail").len(), 952);
        assert_eq!(opened.read_bounded(3000).expect("end").len(), 0);
    }
}

mod listing {
    use super::*;

    #[test]
    fn only_plain_folders_are_listed_and_never_dot_or_dot_dot() {
        let root = tempfile::tempdir().expect("root");
        let outside = tempfile::tempdir().expect("outside");
        fs::create_dir(root.path().join("one")).expect("folder");
        fs::create_dir(root.path().join("two")).expect("folder");
        fs::write(root.path().join("file"), "x").expect("file");
        link_dir(outside.path(), &root.path().join("link"));

        let (mut names, identity) = list_folders_beneath(root.path(), None).expect("list");
        names.sort();

        assert_eq!(names, ["one", "two"]);
        assert_eq!(identity, file_identity(root.path()).expect("root identity"));
    }

    #[test]
    fn a_missing_root_is_not_found() {
        let root = tempfile::tempdir().expect("root");
        let result = list_folders_beneath(&root.path().join("none"), None);
        assert_eq!(result.expect_err("missing"), BeneathRefusal::NotFound);
    }
}

mod open_regular_bounded_checks {
    use super::*;

    fn scratch_with_file() -> (tempfile::TempDir, std::path::PathBuf) {
        let folder = tempfile::tempdir().expect("scratch");
        let file = folder.path().join("settings.json");
        fs::write(&file, "{}").expect("file");
        (folder, file)
    }

    #[test]
    fn a_link_to_a_regular_file_opens() {
        let (folder, file) = scratch_with_file();
        let link = folder.path().join("link.json");
        link_file(&file, &link);

        let mut opened = bounded_in_time(&link, &[]).expect("open");

        assert_eq!(opened.root_identity, None);
        assert_eq!(opened.read_bounded(0).expect("read"), b"{}");
    }

    #[test]
    fn a_missing_file_is_not_found() {
        let folder = tempfile::tempdir().expect("scratch");
        let result = bounded_in_time(&folder.path().join("none"), &[]);
        assert_eq!(refusal(result), BeneathRefusal::NotFound);
    }

    #[test]
    fn a_file_over_the_limit_is_refused() {
        let folder = tempfile::tempdir().expect("scratch");
        let file = folder.path().join("big.json");
        fs::write(&file, vec![b'x'; OVER_LIMIT_BYTES]).expect("file");
        assert_eq!(
            refusal(bounded_in_time(&file, &[])),
            BeneathRefusal::TooLarge
        );
    }

    #[test]
    fn a_second_hard_link_is_refused() {
        let (folder, file) = scratch_with_file();
        fs::hard_link(&file, folder.path().join("second.json")).expect("link");
        assert_eq!(
            refusal(bounded_in_time(&file, &[])),
            BeneathRefusal::HardLinked
        );
    }

    #[test]
    fn a_file_whose_identity_is_refused_is_refused_through_a_link() {
        let (folder, file) = scratch_with_file();
        let credentials = folder.path().join(".credentials.json");
        fs::write(&credentials, "secret").expect("credentials");
        let refused = [file_identity(&credentials).expect("identity")];
        let link = folder.path().join("via-link.json");
        link_file(&credentials, &link);

        assert!(bounded_in_time(&file, &refused).is_ok());
        assert_eq!(
            refusal(bounded_in_time(&link, &refused)),
            BeneathRefusal::RefusedIdentity
        );
    }

    #[test]
    fn a_hard_link_to_a_refused_file_is_refused_as_hard_linked() {
        let folder = tempfile::tempdir().expect("scratch");
        let credentials = folder.path().join(".credentials.json");
        fs::write(&credentials, "secret").expect("credentials");
        let refused = [file_identity(&credentials).expect("identity")];
        let hard = folder.path().join("via-hard.json");
        fs::hard_link(&credentials, &hard).expect("hard link");

        assert_eq!(
            refusal(bounded_in_time(&hard, &refused)),
            BeneathRefusal::HardLinked
        );
    }

    #[test]
    fn a_sign_in_file_name_is_refused_by_name() {
        let folder = tempfile::tempdir().expect("scratch");
        for name in [".credentials.json", ".claude.json.backup", ".claude.json"] {
            let file = folder.path().join(name);
            fs::write(&file, "secret").expect("file");
            assert_eq!(
                refusal(bounded_in_time(&file, &[])),
                BeneathRefusal::RefusedName,
                "{name}"
            );
        }
    }

    #[test]
    fn a_link_to_a_sign_in_file_outside_the_refused_list_is_refused_by_name() {
        let folder = tempfile::tempdir().expect("scratch");
        for name in [".credentials.json", ".claude.json.backup", ".claude.json"] {
            fs::write(folder.path().join(name), "secret").expect("file");
            let link = folder.path().join(format!("link{name}"));
            link_file(&folder.path().join(name), &link);
            assert_eq!(
                refusal(bounded_in_time(&link, &[])),
                BeneathRefusal::RefusedName,
                "{name}"
            );
        }
    }
}
