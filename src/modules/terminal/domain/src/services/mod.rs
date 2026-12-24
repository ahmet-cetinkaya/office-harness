// SPDX-License-Identifier: AGPL-3.0-or-later

mod batch_script_rules;
mod input_draft;
mod input_line;
mod open_question;
mod opencode_start_screen;
mod program_status_scanner;
mod query_scanner;
mod question_keys;
mod question_lines;
mod standing_question;
mod viewer_reports;
mod visible_output_run;

pub use batch_script_rules::{
    BatchRefusal, first_batch_refusal, first_unsafe_batch_argument, first_unsafe_batch_character,
    is_batch_script,
};
pub use input_draft::{InputDraft, SentLine};
pub use input_line::{shows_typed_text, times_command_shows};
pub use open_question::{QuestionMarkers, shows_open_question, shows_open_question_with};
pub use opencode_start_screen::OpencodeStartScreen;
pub use program_status_scanner::ProgramStatusScanner;
pub use query_scanner::{FoundQuery, QueryScanner};
pub use question_keys::QuestionKeys;
pub use question_lines::question_lines;
pub use standing_question::{QuestionChange, StandingQuestion};
pub use viewer_reports::{is_typing, query_answer_length, viewer_report_length, without_reports};
pub use visible_output_run::VisibleOutputRun;
