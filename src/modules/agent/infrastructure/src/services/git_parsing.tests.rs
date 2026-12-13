// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn record(kind: ChangeKind, path: &str, old_path: Option<&str>) -> ChangeRecord {
    ChangeRecord {
        kind,
        path: path.to_owned(),
        old_path: old_path.map(str::to_owned),
    }
}

#[test]
fn every_status_form_is_read() {
    let output = b"# branch.oid abc\0\
        1 .M N... 100644 100644 100644 aaa bbb dir/a b.txt\0\
        1 A. N... 000000 100644 100644 000 bbb new.txt\0\
        1 .D N... 100644 100644 000000 aaa aaa gone.txt\0\
        1 .T N... 100644 100644 120000 aaa aaa linked\0\
        1 .M S.M. 160000 160000 160000 aaa aaa module\0\
        2 R. N... 100644 100644 100644 aaa bbb R100 new name.txt\0old name.txt\0\
        u UU N... 100644 100644 100644 100644 a b c both.txt\0\
        ? untracked file.txt\0\
        ! ignored.log\0";

    assert_eq!(
        parse_status(output),
        [
            record(ChangeKind::Modified, "dir/a b.txt", None),
            record(ChangeKind::Added, "new.txt", None),
            record(ChangeKind::Deleted, "gone.txt", None),
            record(ChangeKind::TypeChanged, "linked", None),
            record(ChangeKind::Submodule, "module", None),
            record(ChangeKind::Renamed, "new name.txt", Some("old name.txt")),
            record(ChangeKind::Conflicted, "both.txt", None),
            record(ChangeKind::Untracked, "untracked file.txt", None),
        ]
    );
}

#[test]
fn a_staged_add_that_is_modified_after_is_still_added() {
    let output = b"1 AM N... 000000 100644 100644 000 bbb new.txt\0";
    assert_eq!(parse_status(output)[0].kind, ChangeKind::Added);
}

#[test]
fn name_status_reads_plain_and_renamed_records() {
    let output = b"M\0a.txt\0A\0b.txt\0D\0c.txt\0T\0d\0R100\0old.txt\0new.txt\0";

    assert_eq!(
        parse_name_status(output),
        [
            record(ChangeKind::Modified, "a.txt", None),
            record(ChangeKind::Added, "b.txt", None),
            record(ChangeKind::Deleted, "c.txt", None),
            record(ChangeKind::TypeChanged, "d", None),
            record(ChangeKind::Renamed, "new.txt", Some("old.txt")),
        ]
    );
}

#[test]
fn log_records_are_read_with_a_subject_that_holds_the_field_text() {
    let output = "aaaa\u{1f}aa\u{1f}Ana\u{1f}1700000000\u{1f}first\u{1e}\nbbbb\u{1f}bb\u{1f}Bo\u{1f}1700000001\u{1f}second one\u{1e}\n";

    let records = parse_log(output.as_bytes());

    assert_eq!(records.len(), 2);
    assert_eq!(records[0].id, "aaaa");
    assert_eq!(records[0].author_seconds, 1_700_000_000);
    assert_eq!(records[1].subject, "second one");
    assert_eq!(parse_log(b""), Vec::new());
}

#[test]
fn the_diff_body_starts_at_the_first_hunk() {
    let output = b"diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n";

    let DiffBody::Text(start) = diff_body(output) else {
        panic!("a text diff");
    };

    assert!(output[start..].starts_with(b"@@ -1 +1 @@\n"));
}

#[test]
fn binary_and_empty_diffs_are_told_apart() {
    assert_eq!(
        diff_body(b"diff --git a/x b/x\nBinary files a/x and b/x differ\n"),
        DiffBody::Binary
    );
    assert_eq!(diff_body(b""), DiffBody::Empty);
    assert_eq!(
        diff_body(b"diff --git a/x b/y\nsimilarity index 100%\nrename from x\nrename to y\n"),
        DiffBody::Empty
    );
}

#[test]
fn diff_headers_of_only_the_requested_paths_pass() {
    assert!(diff_names_only(b"", &["x"]));
    assert!(diff_names_only(
        b"diff --git a/x b/x\n@@ -1 +1 @@\n-diff --git a/y b/y\n+old\n",
        &["x"]
    ));
    assert!(diff_names_only(
        b"diff --git a/old b/new\nsimilarity index 90%\n",
        &["new", "old"]
    ));
    let type_change = b"diff --git a/x b/x\ndeleted file mode 100644\n\
        diff --git a/x b/x\nnew file mode 120000\n";
    assert!(diff_names_only(type_change, &["x"]));
    assert!(diff_names_only(
        b"diff --git a/sp ace b/sp ace\n",
        &["sp ace"]
    ));
}

#[test]
fn a_diff_header_of_another_path_or_a_third_header_fails() {
    let folder = b"diff --git a/foo b/foo\ndeleted file mode 100644\n\
        diff --git a/foo/.env b/foo/.env\nnew file mode 100644\n+TOKEN=x\n";
    assert!(!diff_names_only(folder, &["foo"]));
    assert!(!diff_names_only(b"diff --git a/x b/y\n", &["x"]));
    let three = b"diff --git a/x b/x\ndiff --git a/x b/x\ndiff --git a/x b/x\n";
    assert!(!diff_names_only(three, &["x"]));
}

#[test]
fn diff_header_names_are_matched_in_git_quoted_form() {
    let accented = "diff --git \"a/caf\\303\\251\" \"b/caf\\303\\251\"\n";
    assert!(diff_names_only(accented.as_bytes(), &["café"]));
    assert!(!diff_names_only(
        "diff --git a/café b/café\n".as_bytes(),
        &["café"]
    ));
    assert!(diff_names_only(
        b"diff --git \"a/t\\\"q\\\\\\t\\177\" \"b/t\\\"q\\\\\\t\\177\"\n",
        &["t\"q\\\t\x7f"]
    ));
    let escaped_secret = b"diff --git \"a/foo\\n\" \"b/foo\\n\"\n\
        diff --git \"a/foo\\n/.env\" \"b/foo\\n/.env\"\n";
    assert!(!diff_names_only(escaped_secret, &["foo\n"]));
}

#[test]
fn an_untracked_file_diff_adds_every_line() {
    assert_eq!(
        added_file_diff(b"one\ntwo\n"),
        b"@@ -0,0 +1,2 @@\n+one\n+two\n"
    );
    assert_eq!(added_file_diff(b"one\n"), b"@@ -0,0 +1 @@\n+one\n");
    assert_eq!(
        added_file_diff(b"one\ntwo"),
        b"@@ -0,0 +1,2 @@\n+one\n+two\n\\ No newline at end of file\n"
    );
    assert_eq!(added_file_diff(b""), Vec::<u8>::new());
    assert_eq!(added_file_diff(b"\n"), b"@@ -0,0 +1 @@\n+\n");
}

const ZERO: &str = "0000000000000000000000000000000000000000";
const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";

fn raw(change: ChangeRecord, modes: (&str, &str), blobs: (&str, &str)) -> RawRecord {
    RawRecord {
        change,
        old_mode: modes.0.to_owned(),
        new_mode: modes.1.to_owned(),
        old_blob: blobs.0.to_owned(),
        new_blob: blobs.1.to_owned(),
    }
}

fn raw_line(modes: &str, blobs: (&str, &str), status: &str, paths: &[&[u8]]) -> Vec<u8> {
    let mut line = format!(":{modes} {} {} {status}\0", blobs.0, blobs.1).into_bytes();
    for path in paths {
        line.extend_from_slice(path);
        line.push(0);
    }
    line
}

#[test]
fn raw_records_of_every_status_are_read() {
    let output = [
        raw_line("000000 100644", (ZERO, NEW), "A", &[b"new.txt"]),
        raw_line("100644 100644", (OLD, NEW), "M", &[b"dir/a b.txt"]),
        raw_line("100644 000000", (OLD, ZERO), "D", &[b"gone.txt"]),
        raw_line("100644 120000", (OLD, NEW), "T", &[b"linked"]),
        raw_line(
            "100644 100644",
            (OLD, OLD),
            "R100",
            &[b"old.txt", b"same.txt"],
        ),
        raw_line(
            "100644 100644",
            (OLD, NEW),
            "R087",
            &[b"a/old.txt", b"b/new.txt"],
        ),
    ]
    .concat();

    assert_eq!(
        parse_raw(&output),
        [
            raw(
                record(ChangeKind::Added, "new.txt", None),
                ("000000", "100644"),
                (ZERO, NEW)
            ),
            raw(
                record(ChangeKind::Modified, "dir/a b.txt", None),
                ("100644", "100644"),
                (OLD, NEW)
            ),
            raw(
                record(ChangeKind::Deleted, "gone.txt", None),
                ("100644", "000000"),
                (OLD, ZERO)
            ),
            raw(
                record(ChangeKind::TypeChanged, "linked", None),
                ("100644", "120000"),
                (OLD, NEW)
            ),
            raw(
                record(ChangeKind::Renamed, "same.txt", Some("old.txt")),
                ("100644", "100644"),
                (OLD, OLD)
            ),
            raw(
                record(ChangeKind::Renamed, "b/new.txt", Some("a/old.txt")),
                ("100644", "100644"),
                (OLD, NEW)
            ),
        ]
    );
}

#[test]
fn a_submodule_on_either_side_is_a_submodule() {
    let output = [
        raw_line("100644 160000", (OLD, NEW), "T", &[b"became"]),
        raw_line("160000 100644", (OLD, NEW), "T", &[b"was"]),
        raw_line("160000 160000", (OLD, NEW), "M", &[b"moved"]),
        raw_line("000000 160000", (ZERO, NEW), "A", &[b"added"]),
    ]
    .concat();

    let kinds: Vec<(String, ChangeKind)> = parse_raw(&output)
        .into_iter()
        .map(|raw| (raw.change.path, raw.change.kind))
        .collect();

    assert_eq!(
        kinds,
        ["became", "was", "moved", "added"].map(|path| (path.to_owned(), ChangeKind::Submodule))
    );
}

#[test]
fn raw_paths_keep_a_newline_and_read_bytes_that_are_not_text() {
    let output = [
        raw_line("100644 100644", (OLD, NEW), "M", &[b"two\nlines.txt"]),
        raw_line("100644 100644", (OLD, NEW), "M", &[b"caf\xe9.txt"]),
    ]
    .concat();

    let paths: Vec<String> = parse_raw(&output)
        .into_iter()
        .map(|raw| raw.change.path)
        .collect();

    assert_eq!(paths, ["two\nlines.txt", "caf\u{fffd}.txt"]);
}

#[test]
fn an_empty_raw_output_has_no_record() {
    assert_eq!(parse_raw(b""), []);
}

#[test]
fn a_file_with_the_name_of_a_changed_folder_names_other_changes() {
    let deleted_file = record(ChangeKind::Deleted, "foo", None);
    let folder_file = record(ChangeKind::Added, "foo/.env", None);
    let renamed_onto_folder = record(ChangeKind::Renamed, "cfg", Some("a.txt"));
    let removed_from_folder = record(ChangeKind::Deleted, "cfg/.env", None);
    let unrelated = record(ChangeKind::Added, "foobar/x", None);

    let first = [deleted_file.clone(), folder_file.clone()];
    let second = [renamed_onto_folder.clone(), removed_from_folder];
    let third = [deleted_file.clone(), unrelated];

    assert!(names_other_changes(&first, &deleted_file));
    assert!(!names_other_changes(&first, &folder_file));
    assert!(names_other_changes(&second, &renamed_onto_folder));
    assert!(!names_other_changes(&third, &deleted_file));
}

#[test]
fn an_old_path_that_holds_a_changed_file_names_other_changes() {
    let renamed = record(ChangeKind::Renamed, "b.txt", Some("old"));
    let inside_old = record(ChangeKind::Added, "old/x", None);

    assert!(names_other_changes(
        &[renamed.clone(), inside_old],
        &renamed
    ));
}

#[test]
fn one_file_section_stays_whole() {
    let output = b"diff --git a/x b/x\nindex 1..2\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n";

    assert_eq!(joined_file_sections(output, 1), Some(output.to_vec()));
}

#[test]
fn the_header_of_a_second_allowed_section_is_taken_out() {
    let output = b"diff --git a/x b/x\ndeleted file mode 100644\n--- a/x\n+++ /dev/null\n@@ -1 +0,0 @@\n-a\ndiff --git a/x b/x\nnew file mode 120000\n--- /dev/null\n+++ b/x\n@@ -0,0 +1 @@\n+target\n";

    assert_eq!(
        joined_file_sections(output, 2),
        Some(
            b"diff --git a/x b/x\ndeleted file mode 100644\n--- a/x\n+++ /dev/null\n@@ -1 +0,0 @@\n-a\n@@ -0,0 +1 @@\n+target\n"
                .to_vec()
        )
    );
}

#[test]
fn more_file_sections_than_allowed_are_refused() {
    let section = b"diff --git a/x b/x\n@@ -1 +1 @@\n-a\n+b\n";
    let two = [&section[..], &section[..]].concat();
    let three = [&two[..], &section[..]].concat();

    assert_eq!(joined_file_sections(&two, 1), None);
    assert_eq!(joined_file_sections(&three, 2), None);
}
