// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use sha2::{Digest, Sha256};

/// A program file is read in chunks of this size, so it never sits in memory
/// at once.
const READ_CHUNK_BYTES: usize = 1024 * 1024;

/// The build id of a program file: the SHA-256 of its bytes as lowercase hex.
/// Two builds of one version differ in it whenever their code differs, which
/// the version alone does not show.
///
/// # Errors
/// The file cannot be read.
pub fn program_build_id(program: &Path) -> io::Result<String> {
    let mut reader = BufReader::with_capacity(READ_CHUNK_BYTES, File::open(program)?);
    let mut hasher = Sha256::new();
    loop {
        let chunk = reader.fill_buf()?;
        if chunk.is_empty() {
            return Ok(hex::encode(hasher.finalize()));
        }
        hasher.update(chunk);
        let read = chunk.len();
        reader.consume(read);
    }
}

#[cfg(test)]
#[path = "build_id.tests.rs"]
mod tests;
