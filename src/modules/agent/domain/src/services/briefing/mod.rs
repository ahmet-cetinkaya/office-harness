// SPDX-License-Identifier: AGPL-3.0-or-later

//! The briefing that the office gives an agent about itself and the office
//! channel (0068): which way reaches the CLI, the text, and its cut to the
//! length limit. Pure: the facts come in, the text goes out.

mod ceo_guide;
mod fit;
mod kind;
mod note;
mod role_texts;
mod text;
mod who_am_i;

pub use ceo_guide::{DEFAULT_CEO_GUIDE, DEFAULT_CEO_GUIDE_VERSION};
pub use fit::{BRIEFING_MAX_CHARS, Briefing, BriefingPart, CutPart, PartName};
pub use kind::{
    BriefingKind, BriefingWay, CODEX_INSTRUCTIONS_KEY, WayChoice, briefing_arguments,
    briefing_kind, choose_way, passes_snapshot_option, snapshot_off_arguments, start_setting_names,
    toml_basic_string,
};
pub use note::{Holding, Telling, telling};
pub use role_texts::{MEMBER_TEXT, TEAM_LEAD_TEXT, default_text_of};
pub use text::{
    BriefingFacts, BriefingLead, BriefingMember, BriefingRole, BriefingTeam, BriefingTeamLead,
    CallHelperFacts, MAX_LISTED_MEMBERS, MAX_LISTED_TEAMS, PinnedTitle, SystemPromptFacts,
    build_briefing,
};
pub use who_am_i::{WhoAmI, WhoAmILead, WhoAmIMember, WhoAmITeam, WhoAmITeamLead, who_am_i};
