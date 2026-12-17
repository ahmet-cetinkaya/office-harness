// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const OFFICE_TEXT: &[u8] = b"{\"format_version\":1}";
const TARGET_NAME: &str = "office-backup.json";

struct Folders {
    _root: tempfile::TempDir,
    data: PathBuf,
    save: PathBuf,
}

/// A data folder of the core and a separate folder the person saves into.
fn folders() -> Folders {
    let root = tempfile::tempdir().expect("temp folder");
    let data = root.path().join("data");
    let save = root.path().join("save");
    fs::create_dir(&data).expect("data folder");
    fs::create_dir(&save).expect("save folder");
    Folders {
        _root: root,
        data,
        save,
    }
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("list")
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
fn the_export_file_is_saved_and_reads_back_whole() {
    let folders = folders();
    let target = folders.save.join(TARGET_NAME);

    write_export_file(&target, OFFICE_TEXT, &folders.data).expect("saved");

    assert_eq!(read_import_file(&target).expect("read"), OFFICE_TEXT);
    assert_eq!(names_in(&folders.save), [TARGET_NAME]);
}

#[test]
fn an_existing_file_is_replaced() {
    let folders = folders();
    let target = folders.save.join(TARGET_NAME);
    fs::write(&target, "old office").expect("existing file");

    write_export_file(&target, OFFICE_TEXT, &folders.data).expect("saved");

    assert_eq!(fs::read(&target).expect("read"), OFFICE_TEXT);
    assert_eq!(names_in(&folders.save), [TARGET_NAME]);
}

#[cfg(unix)]
#[test]
fn the_saved_file_is_owner_only_even_over_a_wider_one() {
    use std::os::unix::fs::PermissionsExt;

    let folders = folders();
    let target = folders.save.join(TARGET_NAME);
    fs::write(&target, "old office").expect("existing file");
    fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).expect("widen");

    write_export_file(&target, OFFICE_TEXT, &folders.data).expect("saved");

    let mode = fs::metadata(&target)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn a_target_inside_the_data_folder_is_refused_and_nothing_is_written() {
    let folders = folders();
    let nested = folders.data.join("logs");
    fs::create_dir(&nested).expect("nested folder");

    for target in [folders.data.join(TARGET_NAME), nested.join(TARGET_NAME)] {
        let refused = write_export_file(&target, OFFICE_TEXT, &folders.data);
        assert!(matches!(refused, Err(OfficeFileError::InsideDataFolder)));
    }

    assert_eq!(names_in(&folders.data), ["logs"]);
    assert_eq!(names_in(&nested), Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn a_target_that_reaches_the_data_folder_through_a_symlink_is_refused() {
    let folders = folders();
    let linked_folder = folders.save.join("linked-data");
    std::os::unix::fs::symlink(&folders.data, &linked_folder).expect("folder symlink");
    let server_file = folders.data.join("server.json");
    fs::write(&server_file, "kept").expect("server file");
    let linked_file = folders.save.join(TARGET_NAME);
    std::os::unix::fs::symlink(&server_file, &linked_file).expect("file symlink");

    for target in [linked_folder.join(TARGET_NAME), linked_file] {
        let refused = write_export_file(&target, OFFICE_TEXT, &folders.data);
        assert!(matches!(refused, Err(OfficeFileError::InsideDataFolder)));
    }

    assert_eq!(names_in(&folders.data), ["server.json"]);
    assert_eq!(fs::read_to_string(&server_file).expect("read"), "kept");
}

#[cfg(unix)]
#[test]
fn a_symlink_in_the_data_folder_that_points_outside_is_refused() {
    let folders = folders();
    let outside_file = folders.save.join("elsewhere.json");
    fs::write(&outside_file, "kept").expect("outside file");
    let link_in_data = folders.data.join(TARGET_NAME);
    std::os::unix::fs::symlink(&outside_file, &link_in_data).expect("file symlink");

    let refused = write_export_file(&link_in_data, OFFICE_TEXT, &folders.data);

    assert!(matches!(refused, Err(OfficeFileError::InsideDataFolder)));
    assert_eq!(names_in(&folders.data), [TARGET_NAME]);
    assert!(
        fs::symlink_metadata(&link_in_data)
            .expect("link")
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&outside_file).expect("read"), "kept");
}

#[cfg(unix)]
#[test]
fn the_file_lands_in_the_resolved_folder_of_a_linked_folder() {
    let folders = folders();
    let real = folders.save.join("real");
    fs::create_dir(&real).expect("real folder");
    let linked = folders.save.join("linked");
    std::os::unix::fs::symlink(&real, &linked).expect("folder symlink");

    write_export_file(&linked.join(TARGET_NAME), OFFICE_TEXT, &folders.data).expect("saved");

    assert_eq!(names_in(&real), [TARGET_NAME]);
    assert_eq!(fs::read(real.join(TARGET_NAME)).expect("read"), OFFICE_TEXT);
}

#[test]
fn a_failed_rename_onto_a_folder_leaves_no_temp_file_and_the_folder_as_it_was() {
    let folders = folders();
    let target = folders.save.join(TARGET_NAME);
    fs::create_dir(&target).expect("a folder at the target");
    fs::write(target.join("inside.txt"), "kept").expect("file in the folder");

    let refused = write_export_file(&target, OFFICE_TEXT, &folders.data);

    assert!(matches!(refused, Err(OfficeFileError::Write(_))));
    assert_eq!(names_in(&folders.save), [TARGET_NAME]);
    assert_eq!(
        fs::read_to_string(target.join("inside.txt")).expect("read"),
        "kept"
    );
}

#[cfg(unix)]
#[test]
fn a_read_only_folder_leaves_its_existing_file_byte_for_byte_the_same() {
    use std::os::unix::fs::PermissionsExt;

    let folders = folders();
    let target = folders.save.join(TARGET_NAME);
    fs::write(&target, "old office").expect("existing file");
    fs::set_permissions(&folders.save, fs::Permissions::from_mode(0o500)).expect("read only");

    let refused = write_export_file(&target, OFFICE_TEXT, &folders.data);

    fs::set_permissions(&folders.save, fs::Permissions::from_mode(0o700)).expect("writable");
    assert!(matches!(refused, Err(OfficeFileError::Write(_))));
    assert_eq!(fs::read(&target).expect("read"), b"old office");
    assert_eq!(names_in(&folders.save), [TARGET_NAME]);
}

#[test]
fn a_file_named_like_the_old_sibling_is_not_touched() {
    let folders = folders();
    let target = folders.save.join(TARGET_NAME);
    let sibling = folders.save.join("office-backup.json.new");
    fs::write(&sibling, "the person's file").expect("sibling file");

    write_export_file(&target, OFFICE_TEXT, &folders.data).expect("saved");

    assert_eq!(
        fs::read_to_string(&sibling).expect("read"),
        "the person's file"
    );
}

#[cfg(unix)]
#[test]
fn a_symlink_named_like_the_old_sibling_is_not_followed() {
    let folders = folders();
    let target = folders.save.join(TARGET_NAME);
    let elsewhere = folders.save.join("elsewhere.txt");
    fs::write(&elsewhere, "kept").expect("file elsewhere");
    let sibling = folders.save.join("office-backup.json.new");
    std::os::unix::fs::symlink(&elsewhere, &sibling).expect("sibling symlink");

    write_export_file(&target, OFFICE_TEXT, &folders.data).expect("saved");

    assert!(
        fs::symlink_metadata(&sibling)
            .expect("still there")
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&elsewhere).expect("read"), "kept");
}

#[test]
fn a_failed_folder_sync_after_the_rename_still_counts_as_saved() {
    let folders = folders();
    let target = folders.save.join(TARGET_NAME);

    write_export_file_with(&target, OFFICE_TEXT, &folders.data, |_| {
        Err(io::Error::other("no folder sync"))
    })
    .expect("saved");

    assert_eq!(fs::read(&target).expect("read"), OFFICE_TEXT);
}

#[test]
fn a_folder_is_refused_as_an_import_file() {
    let folders = folders();
    assert!(matches!(
        read_import_file(&folders.save),
        Err(OfficeFileError::NotRegularFile)
    ));
}

#[cfg(unix)]
#[test]
fn a_fifo_is_refused_as_an_import_file_without_being_opened() {
    let folders = folders();
    let path = folders.save.join("pipe");
    let made = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .expect("run mkfifo");
    assert!(made.success());
    assert!(matches!(
        read_import_file(&path),
        Err(OfficeFileError::NotRegularFile)
    ));
}

#[test]
fn an_import_file_over_the_limit_is_refused_by_its_size_before_it_is_read() {
    let folders = folders();
    let path = folders.save.join(TARGET_NAME);
    // A sparse file: the size is reported without the bytes being written.
    File::create(&path)
        .expect("create")
        .set_len(MAX_FILE_BYTES as u64 + 1)
        .expect("set length");
    assert!(matches!(
        read_import_file(&path),
        Err(OfficeFileError::TooLarge)
    ));
}

#[test]
fn an_import_file_of_exactly_the_limit_is_read() {
    let folders = folders();
    let path = folders.save.join(TARGET_NAME);
    File::create(&path)
        .expect("create")
        .set_len(MAX_FILE_BYTES as u64)
        .expect("set length");
    assert_eq!(read_import_file(&path).expect("read").len(), MAX_FILE_BYTES);
}
