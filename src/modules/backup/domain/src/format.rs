// SPDX-License-Identifier: AGPL-3.0-or-later

//! The constants of the export file format.

/// The `format` key of every export file.
pub const FORMAT_NAME: &str = "office-harness-office";

/// The version this build writes and reads. A change to the carried set
/// raises it (the reader refuses a newer version).
pub const FORMAT_VERSION: u32 = 1;

/// The largest file, 32 MiB. The desktop core keeps its own copy in the wire
/// crate because it may not depend on a module crate; a host test compares both.
pub const MAX_FILE_BYTES: usize = 33_554_432;

/// The raw bytes of one chunk of a file on the connection (same rule as
/// `MAX_FILE_BYTES` for the wire copy).
pub const CHUNK_BYTES: usize = 262_144;
