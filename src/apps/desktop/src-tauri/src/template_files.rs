// SPDX-License-Identifier: AGPL-3.0-or-later

//! The two file actions of the templates view (0009 D6). They work on a path
//! the user picked in a system dialog and never on a path from the webview.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use thiserror::Error;

/// The largest import file; the server refuses a longer text too.
pub const MAX_IMPORT_BYTES: u64 = 256 * 1024;

#[derive(Debug, Error)]
pub enum TemplateFileError {
    #[error("the file was not read: it is not a regular file")]
    NotRegularFile,
    #[error("the file was not read: it is larger than 256 KiB")]
    TooLarge,
    #[error("the file was not read: it is not text")]
    NotText,
    #[error("the file was not read: {0}")]
    Read(#[source] io::Error),
    #[error("the file was not written: {0}")]
    Write(#[source] io::Error),
}

/// Why a picked file was not read whole.
#[derive(Debug)]
pub enum CappedReadError {
    NotRegularFile,
    TooLarge,
    Read(io::Error),
}

/// Reads the picked file whole when it is a regular file of at most `cap`
/// bytes. A FIFO or a device is refused before it is opened, because opening
/// a FIFO can wait forever, and a file that the file system reports as longer
/// is refused before a byte is read. The cap also counts the bytes read, as a
/// file may grow after the check.
pub fn read_regular_file(path: &Path, cap: u64) -> Result<Vec<u8>, CappedReadError> {
    let metadata = fs::metadata(path).map_err(CappedReadError::Read)?;
    if !metadata.is_file() {
        return Err(CappedReadError::NotRegularFile);
    }
    if metadata.len() > cap {
        return Err(CappedReadError::TooLarge);
    }
    let file = File::open(path).map_err(CappedReadError::Read)?;
    if !file.metadata().map_err(CappedReadError::Read)?.is_file() {
        return Err(CappedReadError::NotRegularFile);
    }
    let mut bytes = Vec::new();
    file.take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(CappedReadError::Read)?;
    if bytes.len() as u64 > cap {
        return Err(CappedReadError::TooLarge);
    }
    Ok(bytes)
}

/// Reads the picked template file as text.
pub fn read_import_file(path: &Path) -> Result<String, TemplateFileError> {
    let bytes = read_regular_file(path, MAX_IMPORT_BYTES).map_err(|error| match error {
        CappedReadError::NotRegularFile => TemplateFileError::NotRegularFile,
        CappedReadError::TooLarge => TemplateFileError::TooLarge,
        CappedReadError::Read(error) => TemplateFileError::Read(error),
    })?;
    String::from_utf8(bytes).map_err(|_| TemplateFileError::NotText)
}

pub fn write_export_file(path: &Path, contents: &str) -> Result<(), TemplateFileError> {
    fs::write(path, contents).map_err(TemplateFileError::Write)
}

#[cfg(test)]
#[path = "template_files.tests.rs"]
mod tests;
