// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use board_application::common::interfaces::BoardStore;
use board_application::common::interfaces::OfficeDirectory;
use board_application::services::{
    BeginUpload, BeginUploadInput, BoardLock, CreateCard, CreateCardInput, DeleteCard,
    DeleteCardInput, FinishUpload, WriteUploadPart,
};
use board_domain::{AttachmentAuthor, CardStatus, Changer};
use rusqlite::Connection;
use tempfile::TempDir;

use super::*;
use crate::persistence::{BoardRepository, SCRIPTS};

const PNG_BYTES: &[u8] = b"\x89PNG\r\n\x1a\nimage bytes";

fn folder_in(parent: &TempDir) -> AttachmentFolder {
    AttachmentFolder::open(parent.path().join("attachments")).expect("open")
}

fn names_in(folder: &AttachmentFolder) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder.path())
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

fn kept_file(folder: &AttachmentFolder, bytes: &[u8]) -> AttachmentId {
    let id = AttachmentId::generate();
    folder.start(id).expect("start");
    folder.append(id, bytes).expect("append");
    folder.commit(id).expect("commit");
    id
}

#[test]
fn a_file_is_written_to_a_part_file_and_takes_its_place_at_the_commit() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = AttachmentId::generate();

    folder.start(id).expect("start");
    assert_eq!(folder.append(id, b"abcd"), Ok(4));
    assert_eq!(folder.append(id, b"efgh"), Ok(8));
    assert_eq!(folder.part_size(id), Ok(8));
    assert_eq!(folder.part_start(id, 3), Ok(b"abc".to_vec()));
    assert_eq!(folder.part_start(id, 100), Ok(b"abcdefgh".to_vec()));
    assert_eq!(
        folder.read(id, 0, 8),
        Ok(None),
        "not kept before the commit"
    );
    assert_eq!(names_in(&folder), [format!("{id}.part")]);

    folder.commit(id).expect("commit");

    assert_eq!(names_in(&folder), [id.to_string()]);
    assert_eq!(folder.read(id, 0, 100), Ok(Some(b"abcdefgh".to_vec())));
    assert_eq!(folder.read(id, 2, 3), Ok(Some(b"cde".to_vec())));
    assert_eq!(folder.read(id, 8, 3), Ok(Some(Vec::new())));
}

/// A folder that allows a rename but not a read cannot be synced.
#[cfg(unix)]
#[test]
fn a_commit_whose_folder_sync_fails_leaves_no_file() {
    use std::os::unix::fs::PermissionsExt;
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = AttachmentId::generate();
    folder.start(id).expect("start");
    folder.append(id, b"abcd").expect("append");
    let set_mode = |mode| {
        fs::set_permissions(folder.path(), fs::Permissions::from_mode(mode)).expect("mode");
    };
    set_mode(0o300);
    if File::open(folder.path()).is_ok() {
        // The superuser reads every folder, so the sync cannot fail.
        return;
    }

    let result = folder.commit(id);

    set_mode(0o700);
    assert!(result.is_err());
    assert_eq!(names_in(&folder), Vec::<String>::new());
}

#[test]
fn a_write_never_brings_back_a_part_file_that_was_removed() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = AttachmentId::generate();
    folder.start(id).expect("start");
    folder.remove(id).expect("remove");

    assert!(folder.append(id, b"late").is_err());

    assert_eq!(names_in(&folder), Vec::<String>::new());
}

#[test]
fn a_part_file_cannot_be_started_twice() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = AttachmentId::generate();
    folder.start(id).expect("start");

    assert!(folder.start(id).is_err());
}

#[test]
fn a_removed_file_answers_missing_and_removing_it_again_is_not_an_error() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = kept_file(&folder, b"abcd");

    folder.remove(id).expect("remove");

    assert_eq!(folder.read(id, 0, 4), Ok(None));
    assert_eq!(folder.remove(id), Ok(()));
    assert_eq!(names_in(&folder), Vec::<String>::new());
}

#[test]
fn the_start_sweep_removes_an_orphan_and_a_part_file_and_keeps_the_rest() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let with_row = kept_file(&folder, b"has a row");
    let orphan = kept_file(&folder, b"no row");
    let unfinished = AttachmentId::generate();
    folder.start(unfinished).expect("start");
    fs::write(folder.path().join("notes.txt"), b"not ours").expect("foreign file");

    let removed = folder.sweep(&HashSet::from([with_row])).expect("sweep");

    assert_eq!(removed, 2);
    assert_eq!(
        names_in(&folder),
        [with_row.to_string(), "notes.txt".to_owned()]
    );
    assert_eq!(folder.read(orphan, 0, 1), Ok(None));
}

#[test]
fn discarding_a_part_file_keeps_the_kept_file_of_the_id() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = kept_file(&folder, b"abcd");

    assert_eq!(folder.discard_part(id), Ok(()));
    folder.start(id).expect("start");
    assert_eq!(folder.discard_part(id), Ok(()));

    assert_eq!(names_in(&folder), [id.to_string()]);
}

#[test]
fn a_file_named_with_another_form_of_a_uuid_is_not_swept() {
    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let id = AttachmentId::generate();
    let simple = id.to_string().replace('-', "");
    let braced = format!("{{{id}}}");
    let upper = id.to_string().to_uppercase();
    for name in [&simple, &braced, &upper] {
        fs::write(folder.path().join(name), b"foreign").expect("foreign file");
    }

    let removed = folder.sweep(&HashSet::new()).expect("sweep");

    assert_eq!(removed, 0);
    assert_eq!(names_in(&folder).len(), 3);
}

#[cfg(unix)]
#[test]
fn the_folder_and_every_file_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let parent = TempDir::new().expect("temp");
    let folder = folder_in(&parent);
    let part = AttachmentId::generate();
    folder.start(part).expect("start");
    let kept = kept_file(&folder, b"abcd");

    let mode_of = |path: &Path| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;

    assert_eq!(mode_of(folder.path()), 0o700);
    assert_eq!(mode_of(&folder.part_path(part)), 0o600);
    assert_eq!(mode_of(&folder.kept_path(kept)), 0o600);
}

struct EmptyOffice;

impl OfficeDirectory for EmptyOffice {
    fn agent_exists(&self, _id: &str) -> Result<bool, BoardApplicationError> {
        Ok(false)
    }
    fn project_exists(&self, _id: &str) -> Result<bool, BoardApplicationError> {
        Ok(false)
    }
    fn live_agent_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(HashSet::new())
    }
    fn live_project_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(HashSet::new())
    }
}

#[test]
fn a_name_with_path_parts_is_kept_under_its_id_and_a_card_delete_leaves_no_file() {
    let parent = TempDir::new().expect("temp");
    let folder = Arc::new(folder_in(&parent));
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    let store: Arc<dyn BoardStore> =
        Arc::new(BoardRepository::new(Arc::new(Mutex::new(connection))));
    let lock = BoardLock::default();
    let card = CreateCard::new(Arc::clone(&store), Arc::new(EmptyOffice), lock.clone())
        .run(&CreateCardInput {
            title: "card".to_owned(),
            note: String::new(),
            status: CardStatus::Todo,
            project_id: None,
            assignee_id: None,
            changer: Changer::Person,
            request_key: "key".to_owned(),
        })
        .expect("card")
        .card;
    let begin = BeginUpload::new(Arc::clone(&store), folder.clone(), lock.clone());
    let write = WriteUploadPart::new(folder.clone(), lock.clone());
    let finish = FinishUpload::new(Arc::clone(&store), folder.clone(), lock.clone());

    let pending = begin
        .run(&BeginUploadInput {
            card_id: card.id,
            name: "../../x.png".to_owned(),
            size: PNG_BYTES.len() as u64,
            author: AttachmentAuthor::Person,
            required_assignee: None,
        })
        .expect("begin");
    write.run(&pending, PNG_BYTES).expect("part");
    let kept = finish.run(pending).expect("finish").attachment;

    assert_eq!(kept.name.as_str(), "../../x.png");
    assert_eq!(names_in(&folder), [kept.id.to_string()]);
    assert!(!parent.path().join("x.png").exists());

    DeleteCard::new(Arc::clone(&store), folder.clone(), lock)
        .run(DeleteCardInput {
            id: card.id,
            expected_version: card.version,
        })
        .expect("delete");

    assert_eq!(names_in(&folder), Vec::<String>::new());
    assert_eq!(store.attachment_ids(), Ok(HashSet::new()));
}
