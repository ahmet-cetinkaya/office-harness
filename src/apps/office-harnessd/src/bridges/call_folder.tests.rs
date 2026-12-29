// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use tempfile::TempDir;

use super::*;
use crate::config::Config;

/// The folders of the person, as the `PATH` of this system holds them.
fn person_path() -> String {
    joined(&["/opt/tools", "/usr/bin"].map(PathBuf::from))
}

fn joined(folders: &[PathBuf]) -> String {
    let path = env::join_paths(folders).expect("path");
    path.into_string().expect("text")
}

const PROGRAM: &[u8] = b"the program of the server";

struct Place {
    config: Config,
    program: PathBuf,
    _folder: TempDir,
}

impl Place {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = Config::at(folder.path().join("office"));
        crate::bootstrap::prepare_folders(&config).expect("folders");
        let program = folder.path().join("office-harnessd-0.1.0");
        fs::write(&program, PROGRAM).expect("program");
        Self {
            config,
            program,
            _folder: folder,
        }
    }

    fn open(&self) -> CallFolder {
        CallFolder::open(
            self.config.call_folder_path(),
            self.program.clone(),
            crate::bootstrap::open_log(&self.config).expect("log"),
        )
    }

    fn entry(&self) -> PathBuf {
        entry_of(&self.config.call_folder_path())
    }

    fn assert_holds_only_the_helper(&self) {
        let entries = fs::read_dir(self.config.call_folder_path()).expect("folder");
        assert_eq!(entries.count(), 1);
        assert_eq!(fs::read(self.entry()).expect("entry"), PROGRAM);
    }
}

fn path_of_a_session(call_folder: &CallFolder) -> String {
    let mut environment = [
        ("HOME".to_owned(), "/home/ana".to_owned()),
        ("PATH".to_owned(), person_path()),
    ];
    call_folder.put_on_path(&mut environment);
    let [(_, home), (_, path)] = environment;
    assert_eq!(home, "/home/ana");
    path
}

#[test]
fn the_folder_stands_before_the_folders_of_the_person() {
    let place = Place::new();
    let call_folder = place.open();

    let path = path_of_a_session(&call_folder);

    let folder = place.config.call_folder_path();
    assert_eq!(
        path,
        joined(&[folder, "/opt/tools".into(), "/usr/bin".into()])
    );
    place.assert_holds_only_the_helper();
}

#[test]
fn a_changed_folder_is_right_again_before_the_next_session() {
    let place = Place::new();
    let call_folder = place.open();
    fs::remove_file(place.entry()).expect("remove");
    fs::write(place.entry(), "another program").expect("planted");
    fs::write(place.entry().with_file_name("git"), "planted").expect("planted");

    path_of_a_session(&call_folder);

    place.assert_holds_only_the_helper();
}

#[test]
fn a_program_that_is_gone_leaves_the_path_as_it_is() {
    let place = Place::new();
    let call_folder = place.open();
    assert!(call_folder.is_ready());
    fs::remove_file(&place.program).expect("remove");

    let path = path_of_a_session(&call_folder);

    assert_eq!(path, person_path());
    assert!(!call_folder.is_ready());
}

#[cfg(unix)]
#[test]
fn a_folder_that_no_path_can_hold_is_not_ready() {
    let place = Place::new();
    let folder = place.config.call_folder_path().join("with:colon");
    let log = crate::bootstrap::open_log(&place.config).expect("log");
    let call_folder = CallFolder::open(folder, place.program.clone(), log);

    assert_eq!(path_of_a_session(&call_folder), person_path());
    assert!(!call_folder.is_ready());
}

#[cfg(unix)]
#[test]
fn a_second_entry_goes_and_the_right_one_stays_in_place() {
    use std::os::unix::fs::MetadataExt;

    let place = Place::new();
    let call_folder = place.open();
    let inode = || {
        let entry = fs::symlink_metadata(place.entry()).expect("entry");
        entry.ino()
    };
    let earlier = inode();
    fs::write(place.entry().with_file_name("git"), "planted").expect("planted");
    fs::create_dir(place.entry().with_file_name("folder")).expect("planted");

    path_of_a_session(&call_folder);

    place.assert_holds_only_the_helper();
    assert_eq!(inode(), earlier);
}

/// Windows does not remove the file of a running program, which the test
/// program itself is here.
#[cfg(windows)]
#[test]
fn a_second_entry_goes_while_the_program_runs() {
    let mut place = Place::new();
    place.program = env::current_exe().expect("test program");
    let call_folder = place.open();
    let planted = place.entry().with_file_name("git");
    fs::write(&planted, "planted").expect("planted");

    path_of_a_session(&call_folder);

    assert!(call_folder.is_ready());
    assert!(!planted.exists());
    assert!(place.entry().exists());
}
