// SPDX-License-Identifier: AGPL-3.0-or-later

//! The company tree of the office: roles, teams, and the rules that keep
//! the tree a CEO > team lead > member hierarchy.

pub mod entities;
pub mod errors;
pub mod services;
pub mod value_objects;

pub use entities::{Team, TeamId};
pub use errors::HierarchyError;
pub use services::archive::{
    ArchiveSet, ArchivedRow, archive_kept_holds, archive_set, archived_below,
};
pub use services::auto_hold_tracker::{AUTO_HOLD_REFUSAL_COUNT, AutoHoldTracker};
pub use services::call_rules::{
    DIRECTIVE_MAX_CHARS, check_descendant, creation_parent, validate_directive_text,
};
pub use services::hold::{Hold, HoldRefusal, HoldScope, HoldSetter, hold_refusal};
pub use services::place_change::{
    KeptHold, PlaceChange, apply_place_change, covered_by, kept_holds, lead_candidates,
};
pub use services::rate_limits::{LimitKind, LimitRefusal, RATE_WINDOW_SECONDS, RateLimits};
pub use services::rate_windows::{AgentAction, RateWindows};
pub use services::report_rules::{
    DocumentMark, REPORT_MAX_CHARS, ReportKind, ReportReceiver, document_record_part,
    document_seen_part, end_notice_line, person_report_record_text, recorded_report_kind,
    report_line, report_receiver, report_record_text, validate_report_choices,
    validate_report_text,
};
pub use services::restore::{
    NoPlaceReason, RestoreRefusal, RestoredPlace, restore_places, restore_set,
};
pub use services::tree_rules::{
    Placement, TreeRow, check_placement, descendants_in_tree_order, descendants_of,
    is_descendant_of, lead_in_team, parent_in_team, resolved_parent,
};
pub use services::visible_text;
pub use value_objects::{
    EntryId, Role, TASK_ID_MAX_CHARS, TASK_NAME_MAX_CHARS, TaskId, TaskName, TeamName, parse_role,
};
