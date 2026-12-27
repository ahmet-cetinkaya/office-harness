// SPDX-License-Identifier: AGPL-3.0-or-later

//! Schedule rows to the `schedules` records of the export file, and back.

use std::collections::HashMap;
use std::hash::BuildHasher;

use backup_domain::{Link, Maker, NewTemp, Repeat, RepeatKind, Schedule, Target};
use kernel::{AgentId, ScheduleId};
use memory_presentation::review_request_text;
use schedule_domain::OffReason;
use schedule_infrastructure::persistence::backup_store::{
    ScheduleBackupMaker, ScheduleBackupRepeat, ScheduleBackupRow, ScheduleBackupRows,
    ScheduleBackupTarget,
};

use super::memory::{record_scope, stored_scope};
use super::{ExportRefs, ImportIds};
use crate::bridges::{memory_scope_of, reviewed_scope_of};

/// The records in stored order. A target, parent, or maker that the file
/// does not carry becomes a `not_carried` link; a maker keeps the name it had
/// at the make.
#[must_use]
pub fn export_schedules(rows: &ScheduleBackupRows, refs: &ExportRefs) -> Vec<Schedule> {
    rows.schedules
        .iter()
        .filter_map(|row| {
            let reviewed = row.reviewed_scope.as_ref().map(memory_scope_of);
            let reviewed_scope = reviewed.as_ref().map(|scope| record_scope(scope, refs));
            // A weekly review goes with its memory, so it stays behind with a
            // team that is not in the file.
            if reviewed_scope == Some(None) {
                return None;
            }
            Some(Schedule {
                name: row.name.clone(),
                text: row.text.clone(),
                target: record_target(&row.target, refs),
                repeat: record_repeat(&row.repeat),
                maker: record_maker(&row.maker, refs),
                reviewed_scope: reviewed_scope.flatten(),
            })
        })
        .collect()
}

/// The rows with fresh ids, the new ids of their links, and the off reason
/// of each. `agent_names` maps the ref of each agent record to its name, for
/// the name that an agent-made schedule keeps.
#[must_use]
pub fn import_schedules<S: BuildHasher>(
    records: &[Schedule],
    ids: &ImportIds,
    agent_names: &HashMap<String, String, S>,
) -> ScheduleBackupRows {
    ScheduleBackupRows {
        schedules: records
            .iter()
            .filter_map(|record| {
                let reviewed = record.reviewed_scope.as_ref();
                let scope = reviewed.and_then(|scope| stored_scope(scope, ids));
                // A review without its memory stays out, as an entry does.
                if reviewed.is_some() && scope.is_none() {
                    return None;
                }
                Some(ScheduleBackupRow {
                    id: ScheduleId::generate().to_string(),
                    name: record.name.clone(),
                    // The office fixes the text of a review, which names the
                    // project or the team by its new id.
                    text: scope
                        .as_ref()
                        .map_or_else(|| record.text.clone(), review_request_text),
                    target: stored_target(&record.target, ids),
                    repeat: stored_repeat(&record.repeat),
                    maker: stored_maker(&record.maker, ids, agent_names),
                    off_reason: Some(off_reason_of(record)),
                    reviewed_scope: scope.as_ref().map(reviewed_scope_of),
                })
            })
            .collect(),
    }
}

/// Why an imported schedule is off: `imported` when everything it names came
/// in, else the reason of what is missing. A missing target or parent wins
/// over a missing maker, because it needs an edit and the maker does not.
fn off_reason_of(record: &Schedule) -> OffReason {
    let missing_place_reason = match &record.target {
        Target::Agent(link) => (!is_carried(link)).then_some(OffReason::TargetDeleted),
        Target::NewTemp(template) => {
            (!is_carried(&template.parent)).then_some(OffReason::ParentRemoved)
        }
    };
    let maker_is_missing = matches!(&record.maker, Maker::Agent(link) if !is_carried(link));
    match (missing_place_reason, maker_is_missing) {
        (Some(reason), _) => reason,
        (None, true) => OffReason::MakerGone,
        (None, false) => OffReason::Imported,
    }
}

const fn is_carried(link: &Link) -> bool {
    matches!(link, Link::Ref(_))
}

fn record_target(target: &ScheduleBackupTarget, refs: &ExportRefs) -> Target {
    match target {
        ScheduleBackupTarget::Agent { agent_id } => {
            Target::Agent(refs.agent_link(Some(agent_id), None))
        }
        ScheduleBackupTarget::NewTemp {
            parent_id,
            cli_command,
            working_folder,
            own_worktree,
        } => Target::NewTemp(NewTemp {
            parent: refs.agent_link(Some(parent_id), None),
            command: cli_command.clone(),
            working_folder: Some(working_folder.clone()),
            own_worktree: *own_worktree,
        }),
    }
}

fn record_maker(maker: &ScheduleBackupMaker, refs: &ExportRefs) -> Maker {
    match maker {
        ScheduleBackupMaker::Person => Maker::Person(true),
        ScheduleBackupMaker::Agent { agent_id, name } => {
            Maker::Agent(refs.agent_link(Some(agent_id), Some(name)))
        }
    }
}

fn record_repeat(repeat: &ScheduleBackupRepeat) -> Repeat {
    Repeat {
        kind: match repeat.kind.as_str() {
            "once" => RepeatKind::Once,
            "daily" => RepeatKind::Daily,
            "weekly" => RepeatKind::Weekly,
            _ => RepeatKind::EveryHours,
        },
        date: repeat.date.clone(),
        time: repeat.time.clone(),
        days: repeat.days.clone(),
        hours: repeat.hours,
    }
}

fn stored_target(target: &Target, ids: &ImportIds) -> ScheduleBackupTarget {
    match target {
        Target::Agent(link) => ScheduleBackupTarget::Agent {
            agent_id: agent_id_or_fresh(ids, link),
        },
        Target::NewTemp(template) => ScheduleBackupTarget::NewTemp {
            parent_id: agent_id_or_fresh(ids, &template.parent),
            cli_command: template.command.clone(),
            working_folder: template.working_folder.clone().unwrap_or_default(),
            own_worktree: template.own_worktree,
        },
    }
}

fn stored_maker<S: BuildHasher>(
    maker: &Maker,
    ids: &ImportIds,
    agent_names: &HashMap<String, String, S>,
) -> ScheduleBackupMaker {
    match maker {
        Maker::Person(_) => ScheduleBackupMaker::Person,
        Maker::Agent(link) => ScheduleBackupMaker::Agent {
            agent_id: agent_id_or_fresh(ids, link),
            name: maker_name(link, agent_names),
        },
    }
}

fn maker_name<S: BuildHasher>(link: &Link, agent_names: &HashMap<String, String, S>) -> String {
    match link {
        Link::Ref(reference) => agent_names.get(reference).cloned().unwrap_or_default(),
        Link::NotCarried(name) => name.clone(),
        Link::None => String::new(),
    }
}

/// The new id of a carried agent, else a fresh id that matches no row: the
/// columns need an id, and the off reason says the agent is not there.
fn agent_id_or_fresh(ids: &ImportIds, link: &Link) -> String {
    ids.agent_id_for(link)
        .unwrap_or_else(|| AgentId::generate().to_string())
}

fn stored_repeat(repeat: &Repeat) -> ScheduleBackupRepeat {
    ScheduleBackupRepeat {
        kind: match repeat.kind {
            RepeatKind::Once => "once",
            RepeatKind::Daily => "daily",
            RepeatKind::Weekly => "weekly",
            RepeatKind::EveryHours => "every_hours",
        }
        .to_owned(),
        date: repeat.date.clone(),
        time: repeat.time.clone(),
        days: repeat.days.clone(),
        hours: repeat.hours,
    }
}

#[cfg(test)]
#[path = "schedules.tests.rs"]
mod tests;
