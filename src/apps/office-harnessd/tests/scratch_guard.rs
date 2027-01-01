// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The scratch guard of 0061 SC-008: ten trial inputs, each refused or
//! accepted as the spec says, and a refused folder makes no read of its
//! contents and no write. A fake file system counts the calls.

mod support;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use support::guard::{self, GuardFileSystem, Refusal};
use support::scratch_office::ScratchOffice;

const DEFAULT_FOLDER: &str = "/home/owner/.local/share/office-harness";
const DEVELOPMENT_FOLDER: &str = "/home/owner/.local/share/office-harness-dev";
const SCRATCH_ID: &str = "00000000000000000000000000000001";
const OWNER_ID: &str = "000000000000000000000000000000ff";

#[derive(Default)]
struct FakeFileSystem {
    folders: BTreeSet<PathBuf>,
    links: BTreeMap<PathBuf, PathBuf>,
    folders_with_a_file: BTreeSet<PathBuf>,
    content_reads: Cell<usize>,
    writes: Cell<usize>,
}

impl FakeFileSystem {
    fn with_default_folder() -> Self {
        let mut files = Self::default();
        files.folders.insert(PathBuf::from("/"));
        files.add_folder(DEFAULT_FOLDER);
        files.add_folder(DEVELOPMENT_FOLDER);
        files.add_folder("/tmp");
        files.links.insert(
            PathBuf::from("/tmp/to-default"),
            PathBuf::from(DEFAULT_FOLDER),
        );
        files
    }

    fn add_folder(&mut self, folder: &str) {
        for ancestor in Path::new(folder).ancestors() {
            self.folders.insert(ancestor.to_path_buf());
        }
    }
}

impl GuardFileSystem for FakeFileSystem {
    fn current_folder(&self) -> PathBuf {
        PathBuf::from("/tmp")
    }

    fn real_path_if_present(&self, path: &Path) -> Option<PathBuf> {
        if let Some(target) = self.links.get(path) {
            return Some(target.clone());
        }
        self.folders.contains(path).then(|| path.to_path_buf())
    }

    fn holds_file(&self, folder: &Path) -> bool {
        self.content_reads.set(self.content_reads.get() + 1);
        self.folders_with_a_file.contains(folder)
    }

    fn create_folder(&self, _folder: &Path) -> io::Result<()> {
        self.writes.set(self.writes.get() + 1);
        Ok(())
    }
}

/// The data folders that the guard keeps safe: those of both kinds of build.
fn default_folders() -> [PathBuf; 2] {
    [DEFAULT_FOLDER, DEVELOPMENT_FOLDER].map(PathBuf::from)
}

fn refusal_of(files: &FakeFileSystem, folder: &str) -> Refusal {
    guard::prepare_folder(files, &default_folders(), Path::new(folder))
        .expect_err("the folder is refused")
}

fn assert_refused_without_read_or_write(files: &FakeFileSystem, folder: &str, expected: Refusal) {
    assert_eq!(refusal_of(files, folder), expected, "{folder}");
    assert_eq!(files.content_reads.get(), 0, "{folder}: a read of contents");
    assert_eq!(files.writes.get(), 0, "{folder}: a write");
}

#[test]
fn the_default_data_folder_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(&files, DEFAULT_FOLDER, Refusal::IsDefaultFolder);
}

#[test]
fn the_data_folder_of_a_development_build_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(&files, DEVELOPMENT_FOLDER, Refusal::IsDefaultFolder);
}

#[test]
fn the_guard_knows_the_data_folder_of_each_kind_of_build() {
    let names = support::scratch_office::owner_data_folders()
        .iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .collect::<Vec<_>>();

    for identity in [wire::RELEASE_IDENTITY, wire::DEVELOPMENT_IDENTITY] {
        assert!(
            names.iter().any(|folder| {
                Path::new(folder).components().any(|part| {
                    let part = part.as_os_str();
                    part == identity.application || part == identity.bundle_identifier
                })
            }),
            "{identity:?} is not guarded"
        );
    }
}

#[test]
fn a_link_to_the_default_data_folder_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(&files, "/tmp/to-default", Refusal::IsDefaultFolder);
}

#[test]
fn a_relative_path_that_resolves_to_the_default_data_folder_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(
        &files,
        "../home/owner/.local/share/office-harness",
        Refusal::IsDefaultFolder,
    );
}

#[test]
fn a_path_with_parent_steps_into_the_default_data_folder_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(
        &files,
        "/tmp/scratch/../../home/owner/.local/share/office-harness/office",
        Refusal::InsideDefaultFolder,
    );
}

#[test]
fn a_parent_of_the_default_data_folder_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(&files, "/home/owner", Refusal::HoldsDefaultFolder);
}

#[test]
fn a_child_of_the_default_data_folder_is_refused() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(
        &files,
        "/home/owner/.local/share/office-harness/backup",
        Refusal::InsideDefaultFolder,
    );
}

#[test]
fn a_trailing_slash_does_not_hide_the_default_data_folder() {
    let files = FakeFileSystem::with_default_folder();
    assert_refused_without_read_or_write(
        &files,
        "/home/owner/.local/share/office-harness/",
        Refusal::IsDefaultFolder,
    );
}

#[test]
fn a_folder_that_already_holds_a_file_is_refused_and_nothing_is_written() {
    let mut files = FakeFileSystem::with_default_folder();
    files.add_folder("/tmp/used");
    files.folders_with_a_file.insert(PathBuf::from("/tmp/used"));

    assert_eq!(refusal_of(&files, "/tmp/used"), Refusal::AlreadyHoldsFile);
    assert_eq!(files.writes.get(), 0, "a write");
}

#[test]
fn a_keyring_account_built_from_another_folders_id_is_refused() {
    let account = secret_infrastructure::account_for(OWNER_ID);

    assert_eq!(
        guard::check_keyring_account(&account, SCRATCH_ID),
        Err(Refusal::KeyringAccountOfAnotherOffice)
    );
}

#[test]
fn the_account_of_the_default_office_is_refused() {
    // The owner's own id file is never read (0061 OD-9): the account of the
    // default office is any account that the scratch folder's id does not
    // build.
    assert_eq!(
        guard::check_keyring_account("secret-store-key-default", SCRATCH_ID),
        Err(Refusal::KeyringAccountOfAnotherOffice)
    );
}

#[test]
fn a_new_folder_elsewhere_is_accepted_and_made_once() {
    let files = FakeFileSystem::with_default_folder();

    let accepted = guard::prepare_folder(&files, &default_folders(), Path::new("/tmp/scratch-new"));

    assert_eq!(accepted, Ok(PathBuf::from("/tmp/scratch-new")));
    assert_eq!(files.writes.get(), 1);
}

#[test]
fn the_account_of_the_scratch_folders_own_id_is_accepted() {
    let account = secret_infrastructure::account_for(SCRATCH_ID);

    assert_eq!(guard::check_keyring_account(&account, SCRATCH_ID), Ok(()));
}

#[test]
fn a_scratch_office_lies_under_the_temp_folder_and_outside_the_owners_folder() {
    let scratch = ScratchOffice::new();
    let folder = scratch.config().data_folder;

    // Canonical against canonical, on the scratch root that exists: the
    // temp folder is a link on macOS and has short 8.3 names on Windows, so a
    // raw and a canonical path of the same folder differ.
    let root = folder.parent().expect("the scratch root");
    let canonical_root = root.canonicalize().expect("the scratch root exists");
    assert!(canonical_root.starts_with(std::env::temp_dir().canonicalize().expect("temp")));
    for owner_folder in support::scratch_office::owner_data_folders() {
        assert!(!folder.starts_with(owner_folder));
    }
}
