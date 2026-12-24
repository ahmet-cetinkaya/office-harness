// SPDX-License-Identifier: AGPL-3.0-or-later

mod additions_view;
mod agent_action;
mod briefing_view;
mod ceo_guide_view;
mod changed_briefing_texts;
mod cli_version;
mod file_view;
mod given_briefing;
mod model_list;
mod office_action_entry;
mod session_command;
mod session_line;
mod session_name;
mod session_process;
mod session_view;
mod sign_in;
mod start_terminal;
mod title_place;

pub use additions_view::AdditionsView;
pub use agent_action::{AgentAction, AgentActionEntry, AnswerEvent, entries_lost_detail};
pub use briefing_view::{BriefingState, BriefingView, ChangeDelivery};
pub use ceo_guide_view::{CeoGuideOrigin, CeoGuideView, StoredCeoGuide};
pub use changed_briefing_texts::ChangedBriefingTexts;
pub use cli_version::CliVersion;
pub use file_view::{
    BaseKind, BranchComparison, CappedCount, ChangeKind, ChangeList, ChangedFile, CommitDetail,
    CommitPage, CommitSummary, Compared, ComparedTip, ContentState, DiffState, EntryKind,
    FileContent, FileDiff, FolderEntry, FolderListing, LinkTarget,
};
pub use given_briefing::{BriefingSource, ChangeNote, GivenBriefing, SessionHolds};
pub use model_list::{ListedModel, ModelListFailure, ModelListProgram};
pub use office_action_entry::OfficeActionEntry;
pub use session_command::{
    RenameWay, SessionCommand, SessionNaming, SessionPlan, TrackedSession, TrackingRequest,
};
pub use session_line::{SessionLine, TaskSessionLine};
pub use session_name::{SessionNameChange, SessionNameWrite, StoredSessionName};
pub use session_process::{
    ProbeError, ProcessKind, SessionProcess, StoredProcess, SweepOutcome, SweepSummary,
};
pub use session_view::SessionView;
pub use sign_in::{SignIn, StatusCommand, StatusRun, StatusRunResult, UNSAFE_BATCH_TEXT};
pub use start_terminal::{
    PrepareLaunch, PreparedLaunch, StartTerminal, StatusHookStyle, StatusHooksRequest,
};
pub use title_place::TitlePlace;
