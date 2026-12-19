// SPDX-License-Identifier: AGPL-3.0-or-later

mod replace {
    use std::fs;

    use crate::replace_private_file;

    #[test]
    fn replaces_the_contents_and_leaves_no_sibling_behind() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("token");
        fs::write(&path, "old").expect("create file");

        replace_private_file(&path, b"new").expect("replace");

        assert_eq!(fs::read_to_string(&path).expect("read"), "new");
        assert_eq!(fs::read_dir(root.path()).expect("list").count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn the_new_file_is_owner_only_even_over_a_wider_one() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("token");
        fs::write(&path, "old").expect("create file");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("widen");

        replace_private_file(&path, b"new").expect("replace");

        let mode = fs::metadata(&path).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}

mod create_new {
    use std::fs;
    use std::io::{ErrorKind, Write};

    use crate::create_new_private_file;

    #[test]
    fn writes_a_file_that_did_not_exist() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("office-backup.json");

        let mut file = create_new_private_file(&path).expect("create");
        file.write_all(b"office").expect("write");
        drop(file);

        assert_eq!(fs::read(&path).expect("read"), b"office");
    }

    #[test]
    fn refuses_a_path_that_exists_and_leaves_its_file_as_it_was() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("office-backup.json");
        fs::write(&path, "kept").expect("create file");

        let error = create_new_private_file(&path).expect_err("an existing path is refused");

        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&path).expect("read"), "kept");
    }
}

#[cfg(windows)]
mod windows {
    use std::fs::{File, OpenOptions};
    use std::io::Write;

    use crate::create_new_private_file;

    #[test]
    fn no_second_open_reaches_the_file_while_it_is_written() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("office-backup.json");

        let mut file = create_new_private_file(&path).expect("create");
        file.write_all(b"office").expect("write");

        assert!(File::open(&path).is_err());
        assert!(OpenOptions::new().write(true).open(&path).is_err());
    }
}

#[cfg(unix)]
mod unix {
    use std::fs::{self, OpenOptions};
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use crate::{create_new_private_file, create_private_dir_all, open_private_file};

    fn mode_of(path: &Path) -> u32 {
        fs::metadata(path).expect("metadata").permissions().mode() & 0o777
    }

    #[test]
    fn creates_folders_with_owner_only_mode_including_parents() {
        let root = tempfile::tempdir().expect("temporary folder");
        let leaf = root.path().join("parent").join("leaf");

        create_private_dir_all(&leaf).expect("create folders");

        assert_eq!(mode_of(&leaf), 0o700);
        assert_eq!(mode_of(leaf.parent().expect("parent")), 0o700);
    }

    #[test]
    fn narrows_a_folder_that_already_exists_with_wider_access() {
        let root = tempfile::tempdir().expect("temporary folder");
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o755)).expect("widen");

        create_private_dir_all(root.path()).expect("create folders");

        assert_eq!(mode_of(root.path()), 0o700);
    }

    #[test]
    fn creates_files_with_owner_only_mode() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("token");

        open_private_file(&path, OpenOptions::new().write(true)).expect("create file");

        assert_eq!(mode_of(&path), 0o600);
    }

    #[test]
    fn narrows_a_file_that_already_exists_with_wider_access() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("server.log");
        fs::write(&path, "line").expect("create file");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("widen");

        open_private_file(&path, OpenOptions::new().append(true)).expect("open file");

        assert_eq!(mode_of(&path), 0o600);
    }

    #[test]
    fn a_new_private_file_is_owner_only_as_its_handle_reads() {
        let root = tempfile::tempdir().expect("temporary folder");
        let path = root.path().join("office-backup.json");

        let file = create_new_private_file(&path).expect("create");

        let mode = file.metadata().expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn a_symlink_at_the_path_is_refused_and_its_target_is_not_created_or_changed() {
        let root = tempfile::tempdir().expect("temporary folder");
        let missing_target = root.path().join("missing-target");
        let kept_target = root.path().join("kept-target");
        fs::write(&kept_target, "kept").expect("create file");
        for (link_name, target) in [("to-missing", &missing_target), ("to-kept", &kept_target)] {
            let link = root.path().join(link_name);
            std::os::unix::fs::symlink(target, &link).expect("symlink");

            assert!(create_new_private_file(&link).is_err());
        }

        assert!(!missing_target.exists());
        assert_eq!(fs::read_to_string(&kept_target).expect("read"), "kept");
    }
}
