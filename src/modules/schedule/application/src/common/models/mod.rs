// SPDX-License-Identifier: AGPL-3.0-or-later

mod run;

pub use run::{HISTORY_LIMIT, NewRun, RunId, RunOutcome, RunResult, RunVia, ScheduleRun};

/// Who asks for a make, an edit, a switch, or a delete: the person, or an
/// agent by its id and the name it has now.
pub use schedule_domain::Actor as Requester;
