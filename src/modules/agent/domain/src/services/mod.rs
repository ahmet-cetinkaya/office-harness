// SPDX-License-Identifier: AGPL-3.0-or-later

mod command_line;
mod file_rules;
mod status_machine;
mod temp_namer;

pub use command_line::{command_program_stem, program_stem, split_command};
pub use file_rules::{
    BINARY_PREFIX_BYTES, COMMITS_PER_PAGE, COUNT_CAP, LIST_BUDGET_BYTES, MAX_CHANGED_FILES,
    MAX_CONTENT_BYTES, MAX_LIST_ENTRIES, MAX_MESSAGE_BYTES, MAX_SKIP, MAX_STATUS_OUTPUT_BYTES,
    MAX_SUBJECT_CHARS, RelativePath, is_binary, is_secret_looking,
};
pub use status_machine::next_status;
pub use temp_namer::temp_name;
