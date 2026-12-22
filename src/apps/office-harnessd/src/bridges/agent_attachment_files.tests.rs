// SPDX-License-Identifier: AGPL-3.0-or-later

//! The cases of D13: the Unix ones run here; the Windows ones run on the
//! Windows CI job and were written without a Windows machine to run them on.

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

#[cfg(unix)]
mod unix_cases {
    use std::io::Read;
    use std::os::unix::fs::symlink;
    use std::time::{Duration, Instant};

    use tempfile::TempDir;

    use super::super::*;

    const PIPE_ANSWER_LIMIT: Duration = Duration::from_secs(2);

    struct Folders {
        working: TempDir,
        outside: TempDir,
    }

    fn folders() -> Folders {
        Folders {
            working: tempfile::tempdir().expect("working folder"),
            outside: tempfile::tempdir().expect("outside folder"),
        }
    }

    fn plain_name(name: &str) -> String {
        name.to_owned()
    }

    fn open(folders: &Folders, path: &str) -> Result<AgentFile, String> {
        open_agent_file(folders.working.path(), path, &plain_name)
    }

    fn refusal(result: Result<AgentFile, String>) -> String {
        match result {
            Ok(_) => panic!("the path should be refused"),
            Err(reason) => reason,
        }
    }

    fn files_under(folder: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![folder.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in fs::read_dir(&next).expect("folder").flatten() {
                let path = entry.path();
                if path.is_dir() && !path.is_symlink() {
                    pending.push(path);
                } else {
                    found.push(path);
                }
            }
        }
        found
    }

    fn swap_for_pipe(path: &Path) {
        fs::remove_file(path).expect("remove");
        nix::unistd::mkfifo(path, nix::sys::stat::Mode::S_IRWXU).expect("pipe");
    }

    #[test]
    fn a_file_in_the_working_folder_is_read_through_its_handle_with_the_name_of_the_last_part() {
        let folders = folders();
        fs::create_dir(folders.working.path().join("docs")).expect("folder");
        fs::write(folders.working.path().join("docs/notes.txt"), b"hello").expect("file");

        let mut opened = open(&folders, "docs/notes.txt").expect("opened");

        let mut text = String::new();
        opened.reader.read_to_string(&mut text).expect("read");
        assert_eq!(
            (opened.name.as_str(), opened.size, text.as_str()),
            ("notes.txt", 5, "hello")
        );
    }

    #[test]
    fn the_name_goes_through_the_cleaning_of_the_host() {
        let folders = folders();
        fs::write(folders.working.path().join("key-SECRET.txt"), b"x").expect("file");

        let opened = open_agent_file(folders.working.path(), "key-SECRET.txt", &|name| {
            name.replace("SECRET", "[secret NAME]")
        })
        .expect("opened");

        assert_eq!(opened.name, "key-[secret NAME].txt");
    }

    #[test]
    fn a_path_outside_the_folder_a_missing_file_and_a_home_path_are_refused_alike() {
        let folders = folders();
        let outside_file = folders.outside.path().join("outside.txt");
        fs::write(&outside_file, b"x").expect("file");

        let reasons = [
            refusal(open(&folders, outside_file.to_str().expect("utf-8"))),
            refusal(open(&folders, "../outside.txt")),
            refusal(open(&folders, "missing.txt")),
            refusal(open(&folders, "/home/user/.ssh/id_rsa")),
        ];

        assert!(reasons.iter().all(|reason| reason == NOT_IN_WORKING_FOLDER));
    }

    #[test]
    fn a_link_to_a_file_outside_is_refused_and_a_link_to_a_file_inside_is_read() {
        let folders = folders();
        let outside_file = folders.outside.path().join("outside.txt");
        fs::write(&outside_file, b"x").expect("file");
        symlink(&outside_file, folders.working.path().join("out.txt")).expect("link");
        fs::write(folders.working.path().join("real.txt"), b"abc").expect("file");
        symlink("real.txt", folders.working.path().join("in.txt")).expect("link");

        assert_eq!(refusal(open(&folders, "out.txt")), NOT_IN_WORKING_FOLDER);
        assert_eq!(open(&folders, "in.txt").expect("inside link").size, 3);
    }

    #[test]
    fn a_named_pipe_is_refused_at_once_and_no_writer_is_opened() {
        let folders = folders();
        let pipe = folders.working.path().join("pipe.txt");
        nix::unistd::mkfifo(&pipe, nix::sys::stat::Mode::S_IRWXU).expect("pipe");
        let started = Instant::now();

        let reason = refusal(open(&folders, "pipe.txt"));

        assert_eq!(reason, NOT_REGULAR_FILE);
        assert!(started.elapsed() < PIPE_ANSWER_LIMIT);
    }

    #[test]
    fn a_folder_is_refused() {
        let folders = folders();
        fs::create_dir(folders.working.path().join("folder.txt")).expect("folder");

        assert_eq!(refusal(open(&folders, "folder.txt")), NOT_REGULAR_FILE);
        assert_eq!(refusal(open(&folders, "")), NOT_REGULAR_FILE);
    }

    fn open_with_swap(folders: &Folders, swap: &dyn Fn()) -> Result<AgentFile, String> {
        let steps = OpenSteps {
            after_check: &|| {},
            after_stat: swap,
        };
        open_agent_file_between(folders.working.path(), "a.txt", &plain_name, &steps)
    }

    #[test]
    fn a_middle_folder_swapped_for_an_outside_link_right_after_the_check_reads_nothing_outside() {
        let folders = folders();
        let inside = folders.working.path().join("a");
        fs::create_dir(&inside).expect("folder");
        fs::write(inside.join("f.txt"), b"inside").expect("file");
        let outside_copy = folders.outside.path().join("f.txt");
        fs::write(&outside_copy, b"outside secret").expect("file");
        let moved = folders.working.path().join("moved");
        let outside = folders.outside.path().to_path_buf();
        let steps = OpenSteps {
            after_check: &|| {
                fs::rename(&inside, &moved).expect("move");
                symlink(&outside, &inside).expect("link");
            },
            after_stat: &|| {},
        };

        let result =
            open_agent_file_between(folders.working.path(), "a/f.txt", &plain_name, &steps);

        assert_eq!(result.err().as_deref(), Some(FILE_NOT_OPENED));
    }

    #[test]
    fn a_working_folder_swapped_for_an_outside_link_right_after_the_check_reads_nothing_outside() {
        let folders = folders();
        let parent = tempfile::tempdir().expect("parent");
        let working = parent.path().join("work");
        fs::create_dir(&working).expect("work");
        fs::write(working.join("f.txt"), b"inside").expect("file");
        fs::write(folders.outside.path().join("f.txt"), b"outside secret").expect("file");
        let moved = parent.path().join("moved");
        let outside = folders.outside.path().to_path_buf();
        let steps = OpenSteps {
            after_check: &|| {
                fs::rename(&working, &moved).expect("move");
                symlink(&outside, &working).expect("link");
            },
            after_stat: &|| {},
        };

        let result = open_agent_file_between(&working, "f.txt", &plain_name, &steps);

        assert_eq!(result.err().as_deref(), Some(WORKING_FOLDER_UNSAFE));
    }

    #[test]
    fn a_file_swapped_for_a_pipe_between_the_check_and_the_open_is_refused_at_once() {
        let folders = folders();
        let path = folders.working.path().join("a.txt");
        fs::write(&path, b"x").expect("file");
        let started = Instant::now();

        let reason = refusal(open_with_swap(&folders, &|| swap_for_pipe(&path)));

        assert_eq!(reason, FILE_CHANGED);
        assert!(started.elapsed() < PIPE_ANSWER_LIMIT);
    }

    #[test]
    fn a_file_swapped_for_a_link_between_the_check_and_the_open_is_refused() {
        let folders = folders();
        let path = folders.working.path().join("a.txt");
        fs::write(&path, b"x").expect("file");
        let outside_file = folders.outside.path().join("outside.txt");
        fs::write(&outside_file, b"secret").expect("file");

        let reason = refusal(open_with_swap(&folders, &|| {
            fs::remove_file(&path).expect("remove");
            symlink(&outside_file, &path).expect("link");
        }));

        assert_eq!(reason, FILE_NOT_OPENED);
    }

    #[test]
    fn a_file_swapped_for_another_file_between_the_check_and_the_open_is_refused() {
        let folders = folders();
        let path = folders.working.path().join("a.txt");
        fs::write(&path, b"x").expect("file");
        let other = folders.working.path().join("other.txt");
        fs::write(&other, b"y").expect("file");

        let reason = refusal(open_with_swap(&folders, &|| {
            fs::rename(&other, &path).expect("replace");
        }));

        assert_eq!(reason, FILE_CHANGED);
    }

    fn copy_in(folders: &Folders, name: &str) -> Result<Box<dyn CopyFile>, String> {
        WorkingFolder::new(folders.working.path().to_path_buf()).create_copy(name)
    }

    fn copy_error(result: Result<Box<dyn CopyFile>, String>) -> String {
        match result {
            Ok(_) => panic!("the copy should be refused"),
            Err(reason) => reason,
        }
    }

    #[test]
    fn a_copy_is_made_in_the_copy_folder_with_its_path_and_mode_0600() {
        use std::os::unix::fs::PermissionsExt;

        let folders = folders();

        let mut copy = copy_in(&folders, "id-notes.txt").expect("copy");
        copy.write_all(b"bytes").expect("write");

        let expected = fs::canonicalize(folders.working.path())
            .expect("canonical")
            .join(COPY_FOLDER_NAME)
            .join("id-notes.txt");
        assert_eq!(copy.path(), expected.to_string_lossy());
        assert_eq!(fs::read(&expected).expect("copy"), b"bytes");
        let mode = fs::metadata(&expected)
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn a_copy_never_overwrites_a_file_and_the_file_stays_as_it_was() {
        let folders = folders();
        let mut first = copy_in(&folders, "id-a.txt").expect("copy");
        first.write_all(b"first").expect("write");

        let reason = copy_error(copy_in(&folders, "id-a.txt"));

        assert_eq!(reason, COPY_EXISTS);
        let kept = folders
            .working
            .path()
            .join(COPY_FOLDER_NAME)
            .join("id-a.txt");
        assert_eq!(fs::read(kept).expect("copy"), b"first");
    }

    #[test]
    fn a_copy_folder_that_is_a_link_or_a_file_is_refused_and_nothing_is_written_outside() {
        let folders = folders();
        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        symlink(folders.outside.path(), &copy_folder).expect("link");

        assert_eq!(
            copy_error(copy_in(&folders, "id-a.txt")),
            COPY_FOLDER_UNSAFE
        );

        fs::remove_file(&copy_folder).expect("remove link");
        fs::write(&copy_folder, b"a file").expect("file");
        assert_eq!(
            copy_error(copy_in(&folders, "id-a.txt")),
            COPY_FOLDER_UNSAFE
        );
        assert_eq!(files_under(folders.outside.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_link_in_the_place_of_the_copy_file_is_refused_and_its_target_is_not_written() {
        let folders = folders();
        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        fs::create_dir(&copy_folder).expect("folder");
        let target = folders.outside.path().join("target.txt");
        symlink(&target, copy_folder.join("id-a.txt")).expect("link");

        let reason = copy_error(copy_in(&folders, "id-a.txt"));

        assert_eq!(reason, COPY_EXISTS);
        assert!(!target.exists());
    }

    #[test]
    fn a_name_with_a_separator_is_refused() {
        let folders = folders();

        for name in ["../x", "a/b", "a\\b", "a\0b"] {
            assert_eq!(
                copy_error(copy_in(&folders, name)),
                COPY_NAME_UNSAFE,
                "{name:?}"
            );
        }
        assert_eq!(files_under(folders.working.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_copy_folder_swapped_for_an_outside_link_after_the_working_folder_is_open_writes_nothing_outside()
     {
        let folders = folders();
        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        let outside = folders.outside.path().to_path_buf();

        let result = create_copy_between(folders.working.path(), "id-a.txt", &|| {
            symlink(&outside, &copy_folder).expect("link");
        });

        assert_eq!(result.err().as_deref(), Some(COPY_FOLDER_UNSAFE));
        assert_eq!(files_under(folders.outside.path()), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_working_folder_swapped_for_an_outside_link_after_it_is_open_writes_nothing_outside() {
        let folders = folders();
        let parent = tempfile::tempdir().expect("parent");
        let working = parent.path().join("work");
        fs::create_dir(&working).expect("work");
        let moved = parent.path().join("moved");
        let outside = folders.outside.path().to_path_buf();

        let mut copy = create_copy_between(&working, "id-a.txt", &|| {
            fs::rename(&working, &moved).expect("move");
            symlink(&outside, &working).expect("link");
        })
        .expect("the copy is made in the folder that was opened");
        copy.write_all(b"bytes").expect("write");

        assert_eq!(files_under(&outside), Vec::<PathBuf>::new());
        assert_eq!(
            fs::read(moved.join(COPY_FOLDER_NAME).join("id-a.txt")).expect("copy"),
            b"bytes"
        );
    }

    #[test]
    fn a_discarded_copy_is_removed() {
        let folders = folders();
        let mut copy = copy_in(&folders, "id-a.txt").expect("copy");
        copy.write_all(b"half").expect("write");

        copy.discard();

        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        assert_eq!(files_under(&copy_folder), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_copy_name_over_255_bytes_is_made_cut_and_a_long_stem_does_not_mislead() {
        let folders = folders();
        let name = board_domain::AttachmentName::parse(&format!("{}.json", "n".repeat(240)))
            .expect("name")
            .copy_file_name(board_domain::AttachmentId::from_u128(3));

        let copy = copy_in(&folders, &name).expect("copy of a long name");

        assert!(name.len() <= 255);
        assert!(Path::new(&copy.path()).exists());
    }
}

/// The cases of the Windows CI job (0090 D13).
#[cfg(windows)]
mod windows_cases {
    use std::os::windows::fs::symlink_file;

    use super::super::*;

    fn plain_name(name: &str) -> String {
        name.to_owned()
    }

    fn open(folder: &Path, path: &str) -> Result<AgentFile, String> {
        open_agent_file(folder, path, &plain_name)
    }

    #[test]
    fn a_network_device_or_pipe_path_gets_the_refusal_of_a_path_outside_the_folder() {
        let working = tempfile::tempdir().expect("working");
        let inside = working.path().join("f.txt");
        fs::write(&inside, b"x").expect("file");
        let long_form = format!(r"\\?\{}", inside.display());

        for path in [
            r"\\127.0.0.1\none\f.txt",
            r"\\.\pipe\none",
            long_form.as_str(),
        ] {
            assert_eq!(
                open(working.path(), path).err().as_deref(),
                Some(NOT_IN_WORKING_FOLDER),
                "{path}"
            );
        }
        assert!(open(working.path(), &inside.display().to_string()).is_ok());
    }

    /// A file link needs a privilege or developer mode; the case is skipped
    /// when it cannot be made.
    #[test]
    fn a_file_link_out_of_the_folder_is_refused() {
        let working = tempfile::tempdir().expect("working");
        let outside = tempfile::tempdir().expect("outside");
        fs::write(outside.path().join("o.txt"), b"x").expect("file");
        if symlink_file(outside.path().join("o.txt"), working.path().join("l.txt")).is_err() {
            return;
        }

        assert!(open(working.path(), "l.txt").is_err());
    }

    #[test]
    fn a_junction_in_the_path_is_refused() {
        let working = tempfile::tempdir().expect("working");
        let outside = tempfile::tempdir().expect("outside");
        fs::write(outside.path().join("o.txt"), b"x").expect("file");
        let junction = working.path().join("j");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(outside.path())
            .output()
            .is_ok_and(|output| output.status.success());
        if !made {
            return;
        }

        assert!(open(working.path(), "j/o.txt").is_err());
    }

    #[test]
    fn the_copy_folder_cannot_be_renamed_while_a_copy_is_written() {
        let working = tempfile::tempdir().expect("working");
        let mut copy = WorkingFolder::new(working.path().to_path_buf())
            .create_copy("id-a.txt")
            .expect("copy");
        copy.write_all(b"half").expect("write");

        let renamed = fs::rename(
            working.path().join(COPY_FOLDER_NAME),
            working.path().join("moved"),
        );

        assert!(renamed.is_err());
    }
}
