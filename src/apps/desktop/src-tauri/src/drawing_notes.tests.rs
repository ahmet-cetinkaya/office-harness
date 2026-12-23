// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{note_path, write_note};

#[test]
fn a_note_stays_until_it_is_taken_away() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("notes");
    let note = note_path(&folder, "0f8d6c1e-1111-4222-8333-944455556666").unwrap();

    write_note(&folder, &note, true).unwrap();
    assert!(note.is_file());
    write_note(&folder, &note, false).unwrap();
    assert!(!note.exists());
    write_note(&folder, &note, false).unwrap();
}

#[test]
fn an_id_cannot_name_a_path() {
    let folder = std::path::Path::new("notes");
    for bad in ["", "..", "../x", "a/b", "a\\b", &"a".repeat(65)] {
        assert_eq!(note_path(folder, bad), None, "{bad}");
    }
}
