// SPDX-License-Identifier: AGPL-3.0-or-later

use std::os::unix::fs::symlink;

use super::*;

fn drop_of(paths: &[&str]) -> FileDrops {
    let drops = FileDrops::default();
    drops.keep(paths.iter().map(PathBuf::from).collect());
    drops
}

#[test]
fn only_files_of_this_machine_count() {
    let own_host = format!("file://{}/tmp/own.txt", glib::host_name());
    let addresses = [
        "file:///tmp/a%20b.txt",
        "file://localhost/tmp/local.txt",
        own_host.as_str(),
        "file://other.example/tmp/far.txt",
        "https://example.org/page",
        "/tmp/no-address.txt",
    ]
    .map(glib::GString::from);

    assert_eq!(
        local_files(&addresses),
        ["/tmp/a b.txt", "/tmp/local.txt", "/tmp/own.txt"].map(PathBuf::from)
    );
}

#[test]
fn the_page_gets_names_and_no_folder() {
    let names = drop_of(&["/home/me/a.txt", "/srv/b.png"]).names();

    assert_eq!(names.names, ["a.txt", "b.png"]);
}

#[test]
fn a_file_is_taken_once_and_only_from_the_last_drop() {
    let drops = drop_of(&["/tmp/a.txt"]);
    let first = drops.names().drop_number;

    assert_eq!(drops.take(first, 0).ok(), Some(PathBuf::from("/tmp/a.txt")));
    assert!(matches!(drops.take(first, 0), Err(DropError::Gone)));
    assert!(matches!(drops.take(first, 1), Err(DropError::Gone)));

    drops.keep(vec![PathBuf::from("/tmp/b.txt")]);
    assert!(matches!(drops.take(first, 0), Err(DropError::Gone)));
}

#[test]
fn a_drop_without_files_forgets_the_files_before_it() {
    let drops = drop_of(&["/tmp/a.txt"]);

    drops.keep(Vec::new());

    assert_eq!(drops.names().names, Vec::<String>::new());
}

#[test]
fn a_drop_hands_over_no_hidden_file_no_folder_and_no_link_out_of_its_folder() {
    let root = tempfile::tempdir().expect("folder");
    let home = root.path().join("home");
    let at = |path: &str| root.path().join(path);
    for folder in ["home/docs", "home/.ssh", "disk/.office/notes"] {
        fs::create_dir_all(at(folder)).expect("folder");
    }
    for file in [
        "home/docs/plan.md",
        "home/docs/.env",
        "home/.ssh/key.txt",
        "disk/.office/notes/note.md",
        "disk/.netrc",
    ] {
        fs::write(at(file), "text").expect("file");
    }
    symlink(at("home/docs/plan.md"), at("home/docs/same.md")).expect("link");
    symlink(at("disk/.office/notes/note.md"), at("home/docs/away.md")).expect("link");
    symlink(at("home/.ssh/key.txt"), at("home/docs/key.md")).expect("link");
    symlink(at("home/.ssh"), at("disk/open")).expect("link");
    let verdict = |path: &str| allowed_file(&at(path), &home);

    let real = at("home/docs/plan.md").canonicalize().expect("path");
    assert_eq!(verdict("home/docs/plan.md").ok(), Some(real.clone()));
    assert_eq!(verdict("home/docs/same.md").ok(), Some(real));
    assert!(verdict("disk/.office/notes/note.md").is_ok());
    for hidden in [
        "home/docs/.env",
        "home/.ssh/key.txt",
        "home/docs/key.md",
        "disk/open/key.txt",
        "disk/.netrc",
    ] {
        assert!(
            matches!(verdict(hidden), Err(DropError::Hidden)),
            "{hidden}"
        );
    }
    assert!(matches!(
        verdict("home/docs/away.md"),
        Err(DropError::LinkAway)
    ));
    assert!(matches!(verdict("home/docs"), Err(DropError::NotRegular)));
    assert!(matches!(
        verdict("home/docs/gone.md"),
        Err(DropError::Read(_))
    ));
}

#[test]
fn a_file_is_read_up_to_one_byte_over_the_limit() {
    let folder = tempfile::tempdir().expect("folder");
    let large = folder.path().join("large.txt");
    File::create(&large)
        .and_then(|file| file.set_len(MAX_COPY_BYTES as u64 + 100))
        .expect("large file");
    let small = folder.path().join("small.txt");
    fs::write(&small, "hello").expect("small file");

    assert_eq!(read_file(&large).expect("read").len(), MAX_COPY_BYTES + 1);
    assert_eq!(read_file(&small).expect("read"), b"hello");
}
