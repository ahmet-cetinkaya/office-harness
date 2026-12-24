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
    use crate::bridges::attachment_copy_folder::{COPY_FOLDER_NOT_MADE, COPY_FOLDER_UNSAFE};

    const PIPE_ANSWER_LIMIT: Duration = Duration::from_secs(2);

    struct Folders {
        working: TempDir,
        outside: TempDir,
        data: TempDir,
    }

    fn folders() -> Folders {
        Folders {
            working: tempfile::tempdir().expect("working folder"),
            outside: tempfile::tempdir().expect("outside folder"),
            data: tempfile::tempdir().expect("data folder"),
        }
    }

    fn guard_of(data_folder: &Path) -> DataFolderGuard {
        DataFolderGuard::open(data_folder)
    }

    fn plain_name(name: &str) -> String {
        name.to_owned()
    }

    fn open(folders: &Folders, path: &str) -> Result<AgentFile, String> {
        open_agent_file(
            folders.working.path(),
            &guard_of(folders.data.path()),
            path,
            &plain_name,
        )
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

        let opened = open_agent_file(
            folders.working.path(),
            &guard_of(folders.data.path()),
            "key-SECRET.txt",
            &|name| name.replace("SECRET", "[secret NAME]"),
        )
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
        open_agent_file_between(
            folders.working.path(),
            &guard_of(folders.data.path()),
            "a.txt",
            &plain_name,
            &steps,
        )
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

        let result = open_agent_file_between(
            folders.working.path(),
            &guard_of(folders.data.path()),
            "a/f.txt",
            &plain_name,
            &steps,
        );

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

        let result = open_agent_file_between(
            &working,
            &guard_of(folders.data.path()),
            "f.txt",
            &plain_name,
            &steps,
        );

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
        WorkingFolder::new(
            folders.working.path().to_path_buf(),
            guard_of(folders.data.path()),
        )
        .create_copy(name)
    }

    fn copy_error(result: Result<Box<dyn CopyFile>, String>) -> String {
        match result {
            Ok(_) => panic!("the copy should be refused"),
            Err(reason) => reason,
        }
    }

    /// `swap` runs once the working folder is open.
    fn swapping(swap: &dyn Fn()) -> CopySteps<'_> {
        CopySteps {
            after_open: swap,
            while_making: &|| {},
        }
    }

    /// `step` runs after each step of making the copy folder.
    fn copy_with_steps(folders: &Folders, step: &dyn Fn()) -> Result<FolderCopy, String> {
        create_copy_between(
            folders.working.path(),
            &guard_of(folders.data.path()),
            "id-a.txt",
            &CopySteps {
                after_open: &|| {},
                while_making: step,
            },
        )
    }

    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .expect("folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_copy_folder_appears_with_its_gitignore_or_not_at_all_after_every_step() {
        let folders = folders();
        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        let seen = std::cell::RefCell::new(Vec::new());

        copy_with_steps(&folders, &|| {
            let text = copy_folder
                .exists()
                .then(|| fs::read(copy_folder.join(".gitignore")).expect("gitignore"));
            seen.borrow_mut().push(text);
        })
        .expect("copy");

        let seen = seen.into_inner();
        assert!(seen.len() > 3, "{seen:?}");
        assert_eq!(seen.last(), Some(&Some(b"*\n".to_vec())));
        assert!(
            seen[..seen.len() - 1].iter().all(Option::is_none),
            "{seen:?}"
        );
        assert_eq!(names_in(folders.working.path()), [COPY_FOLDER_NAME]);
    }

    #[test]
    fn a_copy_folder_that_was_there_keeps_its_files_with_and_without_a_gitignore() {
        for own_gitignore in [None, Some("!*.txt\n")] {
            let folders = folders();
            let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
            fs::create_dir(&copy_folder).expect("folder");
            fs::write(copy_folder.join("mine.txt"), "mine").expect("file");
            if let Some(text) = own_gitignore {
                fs::write(copy_folder.join(".gitignore"), text).expect("gitignore");
            }

            copy_in(&folders, "id-a.txt").expect("copy");

            let kept = fs::read_to_string(copy_folder.join(".gitignore")).ok();
            assert_eq!(kept.as_deref(), own_gitignore);
            assert_eq!(
                fs::read(copy_folder.join("mine.txt")).expect("file"),
                b"mine"
            );
        }
    }

    #[test]
    fn an_empty_folder_that_appears_while_the_copy_folder_is_made_is_not_replaced() {
        use std::os::unix::fs::MetadataExt;

        let folders = folders();
        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        let own_folder = std::cell::Cell::new(None);

        copy_with_steps(&folders, &|| {
            if own_folder.get().is_none() {
                fs::create_dir(&copy_folder).expect("the folder of the person");
                own_folder.set(Some(fs::metadata(&copy_folder).expect("metadata").ino()));
            }
        })
        .expect("copy");

        let now = fs::metadata(&copy_folder).expect("metadata").ino();
        assert_eq!(own_folder.get(), Some(now));
        assert_eq!(names_in(&copy_folder), ["id-a.txt"]);
        assert_eq!(names_in(folders.working.path()), [COPY_FOLDER_NAME]);
    }

    #[test]
    fn a_link_that_appears_while_the_copy_folder_is_made_is_refused() {
        let folders = folders();
        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);

        let result = copy_with_steps(&folders, &|| {
            let _ = symlink(folders.outside.path(), &copy_folder);
        });

        assert_eq!(result.err().as_deref(), Some(COPY_FOLDER_UNSAFE));
        assert_eq!(files_under(folders.outside.path()), Vec::<PathBuf>::new());
        assert_eq!(names_in(folders.working.path()), [COPY_FOLDER_NAME]);
    }

    #[test]
    fn a_gitignore_that_cannot_be_written_leaves_no_folder_and_no_copy() {
        use std::os::unix::fs::PermissionsExt;

        let folders = folders();

        let result = copy_with_steps(&folders, &|| {
            for name in names_in(folders.working.path()) {
                let unfinished = folders.working.path().join(name);
                fs::set_permissions(unfinished, fs::Permissions::from_mode(0o500)).expect("mode");
            }
        });

        assert_eq!(result.err().as_deref(), Some(COPY_FOLDER_NOT_MADE));
        assert_eq!(names_in(folders.working.path()), Vec::<String>::new());
    }

    #[test]
    fn a_gitignore_that_the_office_did_not_make_stays_when_the_making_fails() {
        let folders = folders();

        let result = copy_with_steps(&folders, &|| {
            for name in names_in(folders.working.path()) {
                let gitignore = folders.working.path().join(name).join(".gitignore");
                if !gitignore.exists() {
                    fs::write(gitignore, b"own").expect("the file of another program");
                }
            }
        });

        assert_eq!(result.err().as_deref(), Some(COPY_FOLDER_NOT_MADE));
        let left = names_in(folders.working.path());
        assert_eq!(left.len(), 1, "{left:?}");
        assert_ne!(left[0], COPY_FOLDER_NAME);
        let gitignore = folders.working.path().join(&left[0]).join(".gitignore");
        assert_eq!(fs::read(gitignore).expect("gitignore"), b"own");
    }

    #[test]
    fn two_first_copies_at_the_same_time_share_one_complete_copy_folder() {
        let folders = folders();
        let both = std::sync::Barrier::new(2);

        std::thread::scope(|scope| {
            for name in ["id-a.txt", "id-b.txt"] {
                let (folders, both) = (&folders, &both);
                scope.spawn(move || {
                    both.wait();
                    copy_in(folders, name).expect("copy");
                });
            }
        });

        let copy_folder = folders.working.path().join(COPY_FOLDER_NAME);
        assert_eq!(
            names_in(&copy_folder),
            [".gitignore", "id-a.txt", "id-b.txt"]
        );
        assert_eq!(names_in(folders.working.path()), [COPY_FOLDER_NAME]);
    }

    #[test]
    fn a_working_folder_moved_into_the_data_folder_gets_no_copy_folder() {
        let folders = folders();
        let parent = tempfile::tempdir().expect("parent");
        let working = parent.path().join("work");
        fs::create_dir(&working).expect("work");
        let inside = folders.data.path().join("work");

        let result = create_copy_between(
            &working,
            &guard_of(folders.data.path()),
            "id-a.txt",
            &swapping(&|| fs::rename(&working, &inside).expect("move")),
        );

        assert_eq!(result.err().as_deref(), Some(IN_DATA_FOLDER));
        assert_eq!(names_in(&inside), Vec::<String>::new());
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

        let result = create_copy_between(
            folders.working.path(),
            &guard_of(folders.data.path()),
            "id-a.txt",
            &swapping(&|| {
                symlink(&outside, &copy_folder).expect("link");
            }),
        );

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

        let mut copy = create_copy_between(
            &working,
            &guard_of(folders.data.path()),
            "id-a.txt",
            &swapping(&|| {
                fs::rename(&working, &moved).expect("move");
                symlink(&outside, &working).expect("link");
            }),
        )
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
        assert_eq!(names_in(&copy_folder), [".gitignore"]);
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

    /// An office data folder with two worktrees, under the working folder,
    /// with a text file in each place.
    fn data_folder_below(folders: &Folders) -> (PathBuf, DataFolderGuard) {
        let data = folders.working.path().join("data");
        for folder in [
            "private",
            "worktrees/repo/own",
            "worktrees/repo/own/sub",
            "worktrees/repo/other",
        ] {
            fs::create_dir_all(data.join(folder)).expect("folder");
            fs::write(data.join(folder).join("f.txt"), b"abc").expect("file");
        }
        (data.clone(), guard_of(&data))
    }

    fn open_under(working: &Path, guard: &DataFolderGuard, path: &str) -> Result<u64, String> {
        open_agent_file(working, guard, path, &plain_name).map(|file| file.size)
    }

    fn closed() -> Result<u64, String> {
        Err(IN_DATA_FOLDER.to_owned())
    }

    #[test]
    fn only_the_worktree_that_holds_the_working_folder_is_read_and_written() {
        let folders = folders();
        let (data, guard) = data_folder_below(&folders);
        let own = data.join("worktrees/repo/own");
        let inner = own.join("sub");

        assert_eq!(open_under(&own, &guard, "f.txt"), Ok(3));
        assert_eq!(open_under(&inner, &guard, "f.txt"), Ok(3));
        assert!(create_copy_between(&inner, &guard, "id-a.txt", &swapping(&|| {})).is_ok());
        assert_eq!(
            open_under(&data.join("worktrees/repo"), &guard, "own/f.txt"),
            closed()
        );
        for path in [
            "data/private/f.txt",
            "data/worktrees/repo/own/f.txt",
            "data/worktrees/repo/other/f.txt",
        ] {
            assert_eq!(
                open_under(folders.working.path(), &guard, path),
                closed(),
                "{path}"
            );
        }
    }

    #[test]
    fn a_worktree_swapped_for_a_link_to_the_data_folder_opens_nothing() {
        let folders = folders();
        let (data, guard) = data_folder_below(&folders);
        let own = data.join("worktrees/repo/own");
        fs::rename(&own, data.join("moved")).expect("move");
        symlink(data.join("private"), &own).expect("link");

        assert_eq!(open_under(&own, &guard, "f.txt"), closed());
    }

    #[test]
    fn a_path_of_the_data_folder_that_leads_to_no_file_gets_the_same_refusal() {
        let folders = folders();
        let (data, guard) = data_folder_below(&folders);
        let working = folders.working.path();
        symlink(data.join("private/none.txt"), working.join("nowhere.txt")).expect("link");

        for path in [
            "data/private/none.txt",
            "data/private/none/none.txt",
            "data/private/f.txt/none.txt",
            "nowhere.txt",
        ] {
            assert_eq!(open_under(working, &guard, path), closed(), "{path}");
        }
        assert_eq!(
            open_under(working, &guard, "none.txt"),
            Err(NOT_IN_WORKING_FOLDER.to_owned())
        );
    }

    #[test]
    fn a_folder_moved_into_the_data_folder_after_the_first_check_is_not_read() {
        let folders = folders();
        let (data, guard) = data_folder_below(&folders);
        let moving = folders.working.path().join("a");
        fs::create_dir(&moving).expect("folder");
        fs::write(moving.join("f.txt"), b"x").expect("file");
        let steps = OpenSteps {
            after_check: &|| {},
            after_stat: &|| fs::rename(&moving, data.join("a")).expect("move"),
        };

        let result = open_agent_file_between(
            folders.working.path(),
            &guard,
            "a/f.txt",
            &plain_name,
            &steps,
        );

        assert_eq!(result.err().as_deref(), Some(IN_DATA_FOLDER));
    }

    #[test]
    fn a_data_folder_under_a_renamed_parent_stays_closed() {
        let folders = folders();
        let parent = folders.working.path().join("parent");
        fs::create_dir_all(parent.join("data/private")).expect("data folder");
        fs::write(parent.join("data/private/f.txt"), b"abc").expect("file");
        let guard = guard_of(&parent.join("data"));
        fs::rename(&parent, folders.working.path().join("moved")).expect("rename");
        fs::create_dir_all(parent.join("data/worktrees")).expect("empty folders");

        assert_eq!(
            open_under(folders.working.path(), &guard, "moved/data/private/f.txt"),
            closed()
        );
    }

    #[test]
    fn a_link_in_the_place_of_the_worktrees_folder_opens_nothing() {
        let folders = folders();
        let (data, guard) = data_folder_below(&folders);
        let inner = data.join("private/output");
        fs::create_dir(&inner).expect("folder");
        fs::write(inner.join("f.txt"), b"abc").expect("file");
        fs::rename(data.join("worktrees"), data.join("moved")).expect("move");
        symlink(&data, data.join("worktrees")).expect("link");

        assert_eq!(open_under(&inner, &guard, "f.txt"), closed());
    }

    #[test]
    fn a_data_folder_that_cannot_be_read_closes_every_file() {
        let folders = folders();
        fs::write(folders.working.path().join("f.txt"), b"x").expect("file");
        let gone = guard_of(&folders.data.path().join("gone"));

        assert_eq!(open_under(folders.working.path(), &gone, "f.txt"), closed());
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

    /// A data folder that no test path leads into.
    fn guard_elsewhere(data: &tempfile::TempDir) -> DataFolderGuard {
        DataFolderGuard::open(data.path())
    }

    fn open(folder: &Path, path: &str) -> Result<AgentFile, String> {
        let data = tempfile::tempdir().expect("data");
        open_agent_file(folder, &guard_elsewhere(&data), path, &plain_name)
    }

    #[test]
    fn a_data_folder_below_the_working_folder_is_neither_read_nor_written() {
        let working = tempfile::tempdir().expect("working");
        let data = working.path().join("data");
        fs::create_dir(&data).expect("data");
        fs::write(data.join("stand-in.txt"), b"x").expect("file");
        let guard = DataFolderGuard::open(&data);

        let read = open_agent_file(working.path(), &guard, "DATA/stand-in.txt", &plain_name);
        let written = WorkingFolder::new(data.clone(), guard).create_copy("id-a.txt");

        assert_eq!(read.err().as_deref(), Some(IN_DATA_FOLDER));
        assert!(written.is_err());
        assert!(!data.join(COPY_FOLDER_NAME).exists());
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
    fn the_copy_folder_appears_complete_and_an_empty_folder_there_is_not_replaced() {
        let data = tempfile::tempdir().expect("data");
        let working = tempfile::tempdir().expect("working");
        let copy_folder = working.path().join(COPY_FOLDER_NAME);
        let copy = |step: &dyn Fn()| {
            create_copy_between(
                working.path(),
                &guard_elsewhere(&data),
                "id-a.txt",
                &CopySteps {
                    after_open: &|| {},
                    while_making: step,
                },
            )
            .map(drop)
        };

        copy(&|| {
            if copy_folder.exists() {
                let text = fs::read(copy_folder.join(".gitignore")).expect("gitignore");
                assert_eq!(text, b"*\n");
            }
        })
        .expect("copy");
        assert!(copy_folder.join(".gitignore").exists());
        fs::remove_dir_all(&copy_folder).expect("remove");
        copy(&|| {
            let _ = fs::create_dir(&copy_folder);
        })
        .expect("copy");

        assert!(!copy_folder.join(".gitignore").exists());
        assert!(copy_folder.join("id-a.txt").exists());
        assert_eq!(fs::read_dir(working.path()).expect("folder").count(), 1);
    }

    #[test]
    fn the_copy_folder_cannot_be_renamed_while_a_copy_is_written() {
        let working = tempfile::tempdir().expect("working");
        let data = tempfile::tempdir().expect("data");
        let mut copy = WorkingFolder::new(working.path().to_path_buf(), guard_elsewhere(&data))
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
