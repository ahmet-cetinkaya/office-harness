// SPDX-License-Identifier: AGPL-3.0-or-later

//! The copies of card attachments that leave the office (0090/D14). A PDF
//! opens with the system program from a copy in a private temporary folder of
//! the core, and any attachment saves to a file that the person picks. The
//! core makes every name and path itself, so the webview names none, and it
//! checks the first bytes of a PDF again, whatever the page says it is.

use std::fs::{self, File, Metadata};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use thiserror::Error;
use wire::APP_IDENTITY;

use crate::api_error::{ATTACHMENT_COPY_FAILED, ApiError};
use crate::office_transfer::OfficeRequests;

const FOLDER_NAME: &str = APP_IDENTITY.attachment_copies_folder;
const PDF_SIGNATURE: &[u8] = b"%PDF-";
const PDF_EXTENSION: &str = "pdf";
/// The most bytes of an attachment: 10 MB, as the office keeps it.
pub const MAX_COPY_BYTES: usize = 10_485_760;
/// A copy that the system program may still read stays for this long; the next
/// open removes the older ones.
const MAX_COPY_AGE: Duration = Duration::from_hours(24);
/// How many random names a copy tries before it gives up.
const NAME_ATTEMPTS: u32 = 16;
const READ_KIND: &str = "board.attachment.read";
const FALLBACK_FILE_NAME: &str = "attachment";

/// Makes each name of this process different, with a random part.
static NAME_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum CopyError {
    #[error("the file was not opened: it is not a PDF")]
    NotPdf,
    #[error("the file was not opened: it is larger than 10 MB")]
    TooLarge,
    #[error("the file was not opened: the private folder for copies cannot be used: {0}")]
    Folder(#[source] io::Error),
    #[error("the file was not opened: its copy was not written: {0}")]
    Write(#[source] io::Error),
    #[error("the file was not opened: {0}")]
    Open(#[source] io::Error),
}

impl From<CopyError> for ApiError {
    fn from(error: CopyError) -> Self {
        Self::new(ATTACHMENT_COPY_FAILED, error.to_string())
    }
}

/// The private temporary folder of the copies of this app.
pub struct CopyFolder {
    root: PathBuf,
}

impl CopyFolder {
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// The folder in the temporary folder of the system.
    #[must_use]
    pub fn in_temp_dir() -> Self {
        Self::new(std::env::temp_dir().join(FOLDER_NAME))
    }

    /// Checks the bytes, removes the copies older than 24 hours, writes the
    /// bytes as a new owner-only copy, and calls `open` with its path. A copy
    /// that `open` could not open is removed again. A copy that opened stays,
    /// because the program may still read it when the page is gone.
    ///
    /// # Errors
    /// Fails when the bytes are not a PDF within 10 MB, when the folder or the
    /// copy cannot be made, or when `open` fails.
    pub fn open_pdf(
        &self,
        bytes: &[u8],
        now: SystemTime,
        open: impl FnOnce(&Path) -> io::Result<()>,
    ) -> Result<(), CopyError> {
        if bytes.len() > MAX_COPY_BYTES {
            return Err(CopyError::TooLarge);
        }
        if !bytes.starts_with(PDF_SIGNATURE) {
            return Err(CopyError::NotPdf);
        }
        self.prepare().map_err(CopyError::Folder)?;
        // An old copy that stays is not a reason to refuse a new open.
        let _ = self.remove_older_than(now, MAX_COPY_AGE);
        let path = self.write_copy(bytes).map_err(CopyError::Write)?;
        if let Err(error) = open(&path) {
            let _ = fs::remove_file(&path);
            return Err(CopyError::Open(error));
        }
        Ok(())
    }

    /// Removes every copy. A folder that is not there holds none.
    ///
    /// # Errors
    /// Returns the last error of a copy that could not be removed, after the
    /// others were tried.
    pub fn remove_all(&self) -> io::Result<()> {
        self.remove_where(|_| true)
    }

    /// Makes the folder owner-only, after the check of what is in its place.
    fn prepare(&self) -> io::Result<()> {
        self.is_there()?;
        private_fs::create_private_dir_all(&self.root)
    }

    /// Whether the folder is there. Other users can write to the temporary
    /// folder of the system, so a link in its place, or a folder of another
    /// user, is refused: a copy never lands, and a cleanup never removes, where
    /// a link points.
    fn is_there(&self) -> io::Result<bool> {
        let known = match fs::symlink_metadata(&self.root) {
            Ok(known) => known,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        if !known.is_dir() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "the path is not a folder",
            ));
        }
        if !belongs_to_this_user(&known) {
            return Err(io::Error::new(
                ErrorKind::PermissionDenied,
                "the folder belongs to another user",
            ));
        }
        Ok(true)
    }

    fn write_copy(&self, bytes: &[u8]) -> io::Result<PathBuf> {
        for _ in 0..NAME_ATTEMPTS {
            let path = self.root.join(new_copy_name());
            let mut file = match private_fs::create_new_private_file(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            };
            if let Err(error) = write_and_sync(&mut file, bytes) {
                let _ = fs::remove_file(&path);
                return Err(error);
            }
            return Ok(path);
        }
        Err(io::Error::new(
            ErrorKind::AlreadyExists,
            "no free name for the copy",
        ))
    }

    fn remove_older_than(&self, now: SystemTime, age: Duration) -> io::Result<()> {
        let Some(cutoff) = now.checked_sub(age) else {
            return Ok(());
        };
        self.remove_where(|modified| modified.is_some_and(|time| time < cutoff))
    }

    fn remove_where(&self, is_removed: impl Fn(Option<SystemTime>) -> bool) -> io::Result<()> {
        if !self.is_there()? {
            return Ok(());
        }
        let mut last_error = None;
        for entry in fs::read_dir(&self.root)?.flatten() {
            let is_file = entry.file_type().is_ok_and(|kind| !kind.is_dir());
            let modified = entry.metadata().and_then(|meta| meta.modified()).ok();
            if is_file
                && is_removed(modified)
                && let Err(error) = fs::remove_file(entry.path())
            {
                last_error = Some(error);
            }
        }
        last_error.map_or(Ok(()), Err)
    }
}

#[cfg(unix)]
fn belongs_to_this_user(folder: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    folder.uid() == nix::unistd::geteuid().as_raw()
}

/// The temporary folder of Windows is inside the profile of the user, and std
/// does not tell the owner of a folder there.
#[cfg(not(unix))]
fn belongs_to_this_user(_folder: &Metadata) -> bool {
    true
}

fn write_and_sync(file: &mut File, bytes: &[u8]) -> io::Result<()> {
    file.write_all(bytes)?;
    file.sync_all()
}

/// A name that the page cannot influence: process, counter, and a random part.
fn new_copy_name() -> String {
    let counter = NAME_COUNTER.fetch_add(1, Ordering::Relaxed);
    let random = RandomState::new().hash_one(counter);
    format!(
        "{}-{counter}-{random:016x}.{PDF_EXTENSION}",
        std::process::id()
    )
}

/// The name that the save dialog offers: the last part of the name that the
/// page sent, with no control character, so it never names a folder.
#[must_use]
pub fn suggested_file_name(page_name: &str) -> String {
    let last = page_name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .collect::<String>();
    let trimmed = last.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return FALLBACK_FILE_NAME.to_owned();
    }
    trimmed.to_owned()
}

fn failure(reason: &str) -> ApiError {
    ApiError::new(ATTACHMENT_COPY_FAILED, reason)
}

/// Reads the whole file of an attachment from the office in parts, from offset
/// 0 until the part that ends it. A refusal of the office ends the read with
/// that refusal.
///
/// # Errors
/// Fails when the office refuses, the file is missing, a part is unreadable or
/// empty before the end, or the file is over 10 MB.
pub async fn download_attachment(
    office: &impl OfficeRequests,
    attachment_id: &str,
) -> Result<Vec<u8>, ApiError> {
    let mut bytes = Vec::new();
    loop {
        let answer = office
            .send(
                READ_KIND,
                json!({"attachment_id": attachment_id, "offset": bytes.len()}),
            )
            .await?;
        if answer.get("missing") == Some(&Value::Bool(true)) {
            return Err(failure("the file of the attachment is missing"));
        }
        let part = decoded_part(&answer)?;
        bytes.extend(&part);
        if bytes.len() > MAX_COPY_BYTES {
            return Err(failure("the file is larger than 10 MB"));
        }
        if answer.get("end") == Some(&Value::Bool(true)) {
            return Ok(bytes);
        }
        if part.is_empty() {
            return Err(failure("the office sent an empty part of the file"));
        }
    }
}

fn decoded_part(answer: &Value) -> Result<Vec<u8>, ApiError> {
    answer
        .get("data")
        .and_then(Value::as_str)
        .and_then(|data| STANDARD.decode(data).ok())
        .ok_or_else(|| failure("the office sent a part of the file that is unreadable"))
}

#[cfg(test)]
#[path = "attachment_copies.tests.rs"]
mod tests;
