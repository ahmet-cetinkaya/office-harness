// SPDX-License-Identifier: AGPL-3.0-or-later

pub mod answer_heading;
pub mod archive;
pub mod auto_hold_tracker;
pub mod call_rules;
pub mod hold;
pub mod place_change;
pub mod rate_limits;
pub mod rate_windows;
pub mod report_rules;
pub mod restore;
pub mod tree_rules;

pub use archive::{ArchiveSet, ArchivedRow, archive_kept_holds, archive_set, archived_below};
pub use auto_hold_tracker::{AUTO_HOLD_REFUSAL_COUNT, AutoHoldTracker};
pub use call_rules::{
    DIRECTIVE_MAX_CHARS, check_descendant, creation_parent, validate_directive_text,
};
pub use hold::{Hold, HoldRefusal, HoldScope, HoldSetter, hold_refusal};
pub use kernel::visible_text;
pub use place_change::{
    KeptHold, PlaceChange, apply_place_change, covered_by, kept_holds, lead_candidates,
};
pub use rate_limits::{LimitKind, LimitRefusal, RATE_WINDOW_SECONDS, RateLimits};
pub use rate_windows::{AgentAction, RateWindows};
pub use report_rules::{
    DocumentMark, REPORT_MAX_CHARS, ReportKind, ReportReceiver, document_record_part,
    document_seen_part, end_notice_line, person_report_record_text, recorded_report_kind,
    report_line, report_receiver, report_record_text, validate_report_choices,
    validate_report_text,
};
pub use restore::{NoPlaceReason, RestoreRefusal, RestoredPlace, restore_places, restore_set};
pub use tree_rules::{
    Placement, TreeRow, check_placement, descendants_in_tree_order, descendants_of,
    is_descendant_of, lead_in_team, parent_in_team, resolved_parent,
};
