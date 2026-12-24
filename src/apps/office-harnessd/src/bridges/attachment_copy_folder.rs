// SPDX-License-Identifier: AGPL-3.0-or-later

//! The copy folder of an agent's folder (0105). The office makes it under
//! another name, puts a `.gitignore` in it that keeps git from listing the
//! copies, and only then gives it its name. So a copy folder that the office
//! made is complete or not there, also when the server stops on the way. A
//! folder that is there already stays as it is.

pub(super) use platform::open_or_make;

/// The one folder of an agent's folder where the office writes.
pub const COPY_FOLDER_NAME: &str = ".office-attachments";

pub(super) const COPY_FOLDER_UNSAFE: &str = "the copy folder is not a plain folder";
pub(super) const COPY_FOLDER_NOT_MADE: &str =
    "the office could not make the folder .office-attachments; make it yourself and ask again";

const GITIGNORE_NAME: &str = ".gitignore";
/// Every file of the folder, the `.gitignore` too.
const GITIGNORE_TEXT: &[u8] = b"*\n";

/// The name of the folder until it is complete. A server that stops may leave
/// it, with at most the `.gitignore` in it.
fn unfinished_name() -> String {
    format!("{COPY_FOLDER_NAME}-{}", uuid::Uuid::new_v4().simple())
}

/// Unix: every step goes against the handle of the agent's folder, never
/// through a link.
#[cfg(unix)]
mod platform {
    use std::fs::File;
    use std::io::Write;
    use std::os::fd::{AsRawFd, OwnedFd};

    use rustix::fs::{
        AtFlags, Mode, OFlags, RenameFlags, mkdirat, openat, renameat_with, unlinkat,
    };
    use rustix::io::Errno;

    use super::super::agent_attachment_files::IN_DATA_FOLDER;
    use super::super::office_data_folder::DataFolderGuard;
    use super::{
        COPY_FOLDER_NAME, COPY_FOLDER_NOT_MADE, COPY_FOLDER_UNSAFE, GITIGNORE_NAME, GITIGNORE_TEXT,
        unfinished_name,
    };

    /// 0700.
    const FOLDER_MODE: Mode = Mode::RWXU;
    /// 0600.
    const FILE_MODE: Mode = Mode::RUSR.union(Mode::WUSR);

    /// Opens the copy folder of `working_folder` and makes it when it is
    /// missing. `after_step` runs after each step of the making, for the
    /// tests.
    ///
    /// # Errors
    /// The reason of the refusal, in words that hold no path.
    pub(in super::super) fn open_or_make(
        working_folder: &File,
        guard: &DataFolderGuard,
        after_step: &dyn Fn(),
    ) -> Result<OwnedFd, String> {
        let copy_folder = match open_folder(working_folder, COPY_FOLDER_NAME) {
            Err(Errno::NOENT) => {
                make(working_folder, guard, after_step)?;
                open_folder(working_folder, COPY_FOLDER_NAME)
            }
            opened => opened,
        }
        .map_err(|_| COPY_FOLDER_UNSAFE.to_owned())?;
        if !guard.admits_open(copy_folder.as_raw_fd(), working_folder.as_raw_fd()) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        Ok(copy_folder)
    }

    fn open_folder(parent: &File, name: &str) -> rustix::io::Result<OwnedFd> {
        openat(
            parent,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
    }

    fn make(
        working_folder: &File,
        guard: &DataFolderGuard,
        after_step: &dyn Fn(),
    ) -> Result<(), String> {
        let not_made = |_: Errno| COPY_FOLDER_NOT_MADE.to_owned();
        let unfinished = unfinished_name();
        mkdirat(working_folder, unfinished.as_str(), FOLDER_MODE).map_err(not_made)?;
        after_step();
        let folder = match open_folder(working_folder, &unfinished) {
            Ok(folder) => folder,
            Err(error) => {
                let _ = unlinkat(working_folder, unfinished.as_str(), AtFlags::REMOVEDIR);
                return Err(not_made(error));
            }
        };
        let named = finish(&folder, working_folder, &unfinished, guard, after_step);
        after_step();
        let Err(cause) = named else {
            return Ok(());
        };
        let _ = unlinkat(working_folder, unfinished.as_str(), AtFlags::REMOVEDIR);
        match cause {
            // Another request made the copy folder in the meantime.
            Unnamed::NameIsTaken => Ok(()),
            Unnamed::Refused(reason) => Err(reason.to_owned()),
        }
    }

    /// Why the folder did not get its name.
    enum Unnamed {
        NameIsTaken,
        Refused(&'static str),
    }

    /// Fills the folder and gives it its name, never over anything. When it
    /// fails, it removes the `.gitignore` only if it made that file itself.
    fn finish(
        folder: &OwnedFd,
        working_folder: &File,
        unfinished: &str,
        guard: &DataFolderGuard,
        after_step: &dyn Fn(),
    ) -> Result<(), Unnamed> {
        if !guard.admits_open(folder.as_raw_fd(), working_folder.as_raw_fd()) {
            return Err(Unnamed::Refused(IN_DATA_FOLDER));
        }
        let gitignore =
            create_gitignore(folder).map_err(|_| Unnamed::Refused(COPY_FOLDER_NOT_MADE))?;
        after_step();
        let named = write_text(gitignore)
            .map_err(|_| Unnamed::Refused(COPY_FOLDER_NOT_MADE))
            .and_then(|()| {
                after_step();
                give_name(working_folder, unfinished)
            });
        if named.is_err() {
            let _ = unlinkat(folder, GITIGNORE_NAME, AtFlags::empty());
        }
        named
    }

    fn give_name(working_folder: &File, unfinished: &str) -> Result<(), Unnamed> {
        renameat_with(
            working_folder,
            unfinished,
            working_folder,
            COPY_FOLDER_NAME,
            RenameFlags::NOREPLACE,
        )
        .map_err(|error| match error {
            Errno::EXIST => Unnamed::NameIsTaken,
            _ => Unnamed::Refused(COPY_FOLDER_NOT_MADE),
        })
    }

    fn create_gitignore(folder: &OwnedFd) -> rustix::io::Result<File> {
        openat(
            folder,
            GITIGNORE_NAME,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            FILE_MODE,
        )
        .map(File::from)
    }

    fn write_text(mut file: File) -> std::io::Result<()> {
        file.write_all(GITIGNORE_TEXT)?;
        file.sync_all()
    }
}

/// Windows: the caller holds the agent's folder open, so the names below it
/// stay below it, and every open refuses a link.
#[cfg(windows)]
mod platform {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Write};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::Path;

    use private_fs::windows_rename::rename_to_new_name;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

    use super::super::agent_attachment_files::{IN_DATA_FOLDER, open_folder};
    use super::super::office_data_folder::DataFolderGuard;
    use super::{
        COPY_FOLDER_NAME, COPY_FOLDER_NOT_MADE, COPY_FOLDER_UNSAFE, GITIGNORE_NAME, GITIGNORE_TEXT,
        unfinished_name,
    };

    /// Opens the copy folder of `working` and makes it when it is missing.
    /// `after_step` runs after each step of the making, for the tests.
    ///
    /// # Errors
    /// The reason of the refusal, in words that hold no path.
    pub(in super::super) fn open_or_make(
        working: &Path,
        guard: &DataFolderGuard,
        after_step: &dyn Fn(),
    ) -> Result<File, String> {
        let path = working.join(COPY_FOLDER_NAME);
        if is_missing(&path) {
            make(working, &path, guard, after_step)?;
        }
        let copy_folder = open_folder(&path, COPY_FOLDER_UNSAFE)?;
        if !guard.admits(&path, working) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        Ok(copy_folder)
    }

    fn is_missing(path: &Path) -> bool {
        path.symlink_metadata()
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    }

    fn make(
        working: &Path,
        path: &Path,
        guard: &DataFolderGuard,
        after_step: &dyn Fn(),
    ) -> Result<(), String> {
        let unfinished = working.join(unfinished_name());
        fs::create_dir(&unfinished).map_err(|_| COPY_FOLDER_NOT_MADE.to_owned())?;
        after_step();
        let named = finish(&unfinished, path, working, guard, after_step);
        after_step();
        if named.is_ok() {
            return Ok(());
        }
        let _ = fs::remove_dir(&unfinished);
        // Another request may have made the copy folder in the meantime.
        if is_missing(path) { named } else { Ok(()) }
    }

    /// Fills the folder and gives it its name, never over anything. When it
    /// fails, it removes the `.gitignore` only if it made that file itself.
    fn finish(
        unfinished: &Path,
        path: &Path,
        working: &Path,
        guard: &DataFolderGuard,
        after_step: &dyn Fn(),
    ) -> Result<(), String> {
        let held = open_folder(unfinished, COPY_FOLDER_NOT_MADE)?;
        if !guard.admits(unfinished, working) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        let gitignore =
            create_gitignore(unfinished).map_err(|_| COPY_FOLDER_NOT_MADE.to_owned())?;
        after_step();
        let written = write_text(gitignore);
        drop(held);
        let named = written.and_then(|()| {
            after_step();
            rename_to_new_name(unfinished, path)
        });
        if named.is_err() {
            let _ = fs::remove_file(unfinished.join(GITIGNORE_NAME));
        }
        named.map_err(|_| COPY_FOLDER_NOT_MADE.to_owned())
    }

    fn create_gitignore(folder: &Path) -> io::Result<File> {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(folder.join(GITIGNORE_NAME))
    }

    fn write_text(mut file: File) -> io::Result<()> {
        file.write_all(GITIGNORE_TEXT)?;
        file.sync_all()
    }
}
