// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared kernel: the few domain types that several modules agree on.

mod actor;
mod agent_id;
mod archive_set_id;
mod format_char;
mod name_rule;
mod one_line_name;
mod project_id;
mod schedule_id;
mod text_redactor;
mod timestamp;
mod visible_text;

pub use actor::Actor;
pub use agent_id::{AgentId, AgentIdError};
pub use archive_set_id::{ArchiveSetId, ArchiveSetIdError};
pub use format_char::{is_forbidden_in_one_line_name, is_format_char};
pub use name_rule::NameRule;
pub use one_line_name::{OneLineNameFault, check_one_line_name};
pub use project_id::{ProjectId, ProjectIdError};
pub use schedule_id::{ScheduleId, ScheduleIdError};
pub use text_redactor::{NoRedaction, StreamRedactor, TextRedactor, redactor_of_now};
pub use timestamp::Timestamp;
pub use visible_text::{visible_lines, visible_text};
