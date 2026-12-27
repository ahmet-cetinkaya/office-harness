// SPDX-License-Identifier: AGPL-3.0-or-later

//! The constants of the export file format.

/// The `format` key of every export file.
pub const FORMAT_NAME: &str = "office-harness-office";

/// The version this build writes for an office that an older build can also
/// read. A change to the carried set raises it (the reader refuses a newer
/// version).
pub const FORMAT_VERSION: u32 = 1;

/// The version of a file that holds a team without a lead (0098). The writer
/// uses it only then, so every other file stays readable by older builds.
pub const TEAM_WITHOUT_LEAD_VERSION: u32 = 2;

/// The version of a file that holds memory entries (0100). The writer uses it
/// only then.
pub const MEMORY_VERSION: u32 = 3;

/// The most that the memory entries may take of a file, 8 MiB.
pub const MAX_MEMORY_BYTES: usize = 8_388_608;

/// The largest file, 32 MiB. The desktop core keeps its own copy in the wire
/// crate because it may not depend on a module crate; a host test compares both.
pub const MAX_FILE_BYTES: usize = 33_554_432;

/// The raw bytes of one chunk of a file on the connection (same rule as
/// `MAX_FILE_BYTES` for the wire copy).
pub const CHUNK_BYTES: usize = 262_144;
