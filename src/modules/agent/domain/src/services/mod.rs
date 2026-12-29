// SPDX-License-Identifier: AGPL-3.0-or-later

mod briefing;
mod command_line;
mod file_rules;
mod model_names;
mod model_options;
mod network_path;
mod references;
mod status_machine;
mod temp_namer;

pub use briefing::{
    BRIEFING_MAX_CHARS, Briefing, BriefingFacts, BriefingKind, BriefingLead, BriefingMember,
    BriefingPart, BriefingRole, BriefingTeam, BriefingTeamLead, BriefingWay,
    CODEX_INSTRUCTIONS_KEY, CallHelperFacts, CutPart, DEFAULT_CEO_GUIDE, DEFAULT_CEO_GUIDE_VERSION,
    Holding, MAX_LISTED_MEMBERS, MAX_LISTED_TEAMS, MEMBER_TEXT, PartName, PinnedTitle,
    SystemPromptFacts, TEAM_LEAD_TEXT, Telling, WayChoice, WhoAmI, WhoAmILead, WhoAmIMember,
    WhoAmITeam, WhoAmITeamLead, briefing_arguments, briefing_kind, build_briefing, choose_way,
    default_text_of, passes_snapshot_option, snapshot_off_arguments, start_setting_names, telling,
    toml_basic_string, who_am_i,
};
pub use command_line::{command_program_stem, passes_option, program_stem, split_command};
pub use file_rules::{
    BINARY_PREFIX_BYTES, COMMITS_PER_PAGE, COUNT_CAP, LIST_BUDGET_BYTES, MAX_CHANGED_FILES,
    MAX_CONTENT_BYTES, MAX_LIST_ENTRIES, MAX_MESSAGE_BYTES, MAX_SKIP, MAX_STATUS_OUTPUT_BYTES,
    MAX_SUBJECT_CHARS, RelativePath, is_binary, is_secret_looking,
};
pub use model_names::is_plain_name;
pub use model_options::{
    ChosenOption, ModelChoice, has_only_neutral_options, read_model_choice, without_model_options,
};
pub use network_path::is_network_path;
pub use references::{
    FileReference, MESSAGE_MAX_CHARS, MessageRefusal, ReferenceForm, ReferenceSide,
    ReferenceSource, references_message,
};
pub use status_machine::next_status;
pub use temp_namer::temp_name;
