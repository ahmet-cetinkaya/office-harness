// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use kernel::{AgentId, ScheduleId};
use schedule_domain::{
    Actor, ChangeKind, FIRST_VERSION, FieldError, NAME_FIELD, NAME_MAX_CHARS, OffReason,
    PARENT_FIELD, Repeat, ReviewedScope, Rule, SWITCH_FIELD, Schedule, ScheduleChange,
    TARGET_FIELD, TEMP_COMMAND_FIELD, TEMP_FOLDER_FIELD, Target, TempTemplate, ZoneSource,
    normalize_name, validate_fields, validate_review, validate_template,
};

use crate::common::errors::{ConflictReason, ScheduleApplicationError, SwitchRefusal};
use crate::common::interfaces::{
    AgentCapSource, CommandCheck, ParentCheck, ParentStanding, ReachView, ReviewedMemories,
    SaveLimits, ScheduleCapSource, ScheduleClock, ScheduleReach, ScheduleStore, TargetCheck,
};
use crate::common::models::{Requester, ScheduleRun};

const REVIEW_NAME: &str = "Review of the memory of";
/// A name that is taken gets a number, which needs this many characters.
const ROOM_FOR_NUMBER: usize = 5;

/// The fields the person saves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveInput {
    /// `None` makes a new schedule; an id edits that one.
    pub id: Option<ScheduleId>,
    pub name: String,
    pub text: String,
    pub target: Target,
    pub repeat: Repeat,
    pub switched_on: bool,
}

/// The answer to a switch: the schedule as it is now, and whether the switch
/// kept a change (a switch to the state the schedule already has keeps none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Switched {
    pub schedule: Schedule,
    pub kept: bool,
}

/// The ports that the host provides to the service.
pub struct ScheduleServicePorts {
    pub store: Arc<dyn ScheduleStore>,
    pub clock: Arc<dyn ScheduleClock>,
    pub cap: Arc<dyn ScheduleCapSource>,
    pub agent_cap: Arc<dyn AgentCapSource>,
    pub reach: Arc<dyn ScheduleReach>,
    pub targets: Arc<dyn TargetCheck>,
    pub parents: Arc<dyn ParentCheck>,
    pub commands: Arc<dyn CommandCheck>,
    pub zone: Arc<dyn ZoneSource + Send + Sync>,
    pub memories: Arc<dyn ReviewedMemories>,
}

/// Saves, switches, deletes, and lists schedules for the person and for
/// agents. A save keeps nothing when any field breaks a rule, and a schedule
/// is switched off, never run, by it. Each kept change sets the last changer,
/// raises the version, and joins the schedule's list of changes.
#[derive(Clone)]
pub struct ScheduleService {
    store: Arc<dyn ScheduleStore>,
    clock: Arc<dyn ScheduleClock>,
    cap: Arc<dyn ScheduleCapSource>,
    agent_cap: Arc<dyn AgentCapSource>,
    reach: Arc<dyn ScheduleReach>,
    targets: Arc<dyn TargetCheck>,
    parents: Arc<dyn ParentCheck>,
    commands: Arc<dyn CommandCheck>,
    zone: Arc<dyn ZoneSource + Send + Sync>,
    memories: Arc<dyn ReviewedMemories>,
}

impl ScheduleService {
    #[must_use]
    pub fn new(ports: ScheduleServicePorts) -> Self {
        Self {
            store: ports.store,
            clock: ports.clock,
            cap: ports.cap,
            agent_cap: ports.agent_cap,
            reach: ports.reach,
            targets: ports.targets,
            parents: ports.parents,
            commands: ports.commands,
            zone: ports.zone,
            memories: ports.memories,
        }
    }

    /// # Errors
    /// `Storage`.
    pub fn list(&self) -> Result<Vec<Schedule>, ScheduleApplicationError> {
        self.store.list()
    }

    /// The schedules that `requester` may see: all of them for the person,
    /// and for an agent those that the host says are in its reach.
    ///
    /// # Errors
    /// `Storage`.
    pub fn list_for(
        &self,
        requester: &Requester,
    ) -> Result<Vec<Schedule>, ScheduleApplicationError> {
        let mut schedules = self.store.list()?;
        let reach = self.reach_of(requester);
        schedules.retain(|schedule| reach.allows(&schedule.target, &schedule.maker));
        Ok(schedules)
    }

    /// The identifier of the machine's time zone now, for the view to format
    /// due times in; `None` for a zone that has none.
    #[must_use]
    pub fn zone_name(&self) -> Option<String> {
        self.zone.current().iana_name().map(str::to_owned)
    }

    /// # Errors
    /// `NotFound`, `Storage`.
    pub fn get(&self, id: ScheduleId) -> Result<Schedule, ScheduleApplicationError> {
        self.store.get(id)?.ok_or_else(|| not_found(id))
    }

    /// Creates a schedule, or replaces the one with `id`. A save clears the
    /// off reason, marks every due time up to now as handled (so the time the
    /// schedule was off, or before it was made, never runs), and computes the
    /// next due time. The anchor of an every-N-hours repeat moves only when
    /// the person saves a changed repeat or a schedule that was off now on.
    ///
    /// `expected_version` is the version the requester read; a version that
    /// differs from the stored one is a conflict, and the person may leave it
    /// out. An agent may not switch on a schedule of the person or an
    /// office-off schedule through a save, and its edit of the target (the
    /// new temp's template included) or the text of a schedule of the person
    /// switches the schedule off with `ChangedByAgent`. An agent edit that
    /// changes no field returns the stored schedule, with its version.
    ///
    /// # Errors
    /// `Invalid` with every failing field, `CapReached`, `PerAgentCapReached`,
    /// `Conflict`, `OutOfReach`, `SwitchRefused`, `NotFound` for an unknown
    /// `id` with no version, `Storage`.
    pub fn save(
        &self,
        requester: &Requester,
        expected_version: Option<u32>,
        input: SaveInput,
    ) -> Result<Schedule, ScheduleApplicationError> {
        self.save_for(requester, expected_version, input, None)
    }

    /// The weekly review of `scope`, or `None` when it has none.
    ///
    /// # Errors
    /// `Storage`.
    pub fn review_of(
        &self,
        scope: &ReviewedScope,
    ) -> Result<Option<Schedule>, ScheduleApplicationError> {
        let mut schedules = self.store.list()?;
        schedules.retain(|schedule| schedule.reviewed_scope.as_ref() == Some(scope));
        Ok(schedules.pop())
    }

    /// The name of the memory that a schedule reviews.
    #[must_use]
    pub fn reviewed_name(&self, schedule: &Schedule) -> Option<String> {
        self.memories.name(schedule.reviewed_scope.as_ref()?)
    }

    /// Makes the weekly review of `scope` for the person, or changes the agent
    /// and the time of the one that is there, and switches it on
    /// (0101/FR-010).
    ///
    /// # Errors
    /// Those of `save`, and `NotFound` for a scope that is gone.
    pub fn save_review(
        &self,
        scope: &ReviewedScope,
        target: AgentId,
        repeat: Repeat,
    ) -> Result<Schedule, ScheduleApplicationError> {
        let current = self.review_of(scope)?;
        let (id, name, text) = match current {
            Some(current) => (Some(current.id), current.name, current.text),
            None => (
                None,
                self.free_review_name(scope)?,
                self.memories.request_text(scope),
            ),
        };
        let input = SaveInput {
            id,
            name,
            text,
            target: Target::Agent(target),
            repeat,
            switched_on: true,
        };
        self.save_for(&Requester::Person, None, input, Some(scope.clone()))
    }

    fn free_review_name(&self, scope: &ReviewedScope) -> Result<String, ScheduleApplicationError> {
        let memory = self.memories.name(scope).ok_or_else(|| {
            ScheduleApplicationError::NotFound(format!("no such {}", scope.kind.as_str()))
        })?;
        let taken: HashSet<String> = self
            .store
            .list()?
            .into_iter()
            .map(|schedule| schedule.name.to_lowercase())
            .collect();
        let wanted: String = format!("{REVIEW_NAME} {memory}")
            .chars()
            .take(NAME_MAX_CHARS - ROOM_FOR_NUMBER)
            .collect();
        let wanted = normalize_name(&wanted);
        let numbered = (2..).map(|number| format!("{wanted} {number}"));
        let free = std::iter::once(wanted.clone())
            .chain(numbered)
            .find(|name| !taken.contains(&name.to_lowercase()));
        Ok(free.unwrap_or(wanted))
    }

    /// `new_review` marks a new schedule as the review of a memory; an edit
    /// keeps the mark that the schedule has.
    fn save_for(
        &self,
        requester: &Requester,
        expected_version: Option<u32>,
        mut input: SaveInput,
        new_review: Option<ReviewedScope>,
    ) -> Result<Schedule, ScheduleApplicationError> {
        input.name = normalize_name(&input.name);
        let now = self.clock.now();
        let zone = self.zone.current();
        let existing = input
            .id
            .map(|id| self.current(id, expected_version))
            .transpose()?;
        let maker = existing
            .as_ref()
            .map_or(requester, |existing| &existing.maker);
        let reach = self.reach_of(requester);
        reach.require(&input.target, maker)?;
        if let Some(existing) = &existing {
            reach.require(&existing.target, maker)?;
            refuse_agent_change_of_review(requester, existing)?;
        }
        let reviewed_scope = existing
            .as_ref()
            .map_or(new_review, |existing| existing.reviewed_scope.clone());

        let mut errors = validate_fields(
            &input.name,
            &input.text,
            &input.repeat,
            input.switched_on,
            now,
            &zone,
        );
        errors.extend(self.target_errors(&input.target));
        if let Some(scope) = &reviewed_scope {
            errors.extend(validate_review(
                existing.as_ref(),
                &input.text,
                &input.target,
                &input.repeat,
            ));
            errors.extend(self.reader_error(scope, &input.target));
        }
        if !errors.is_empty() {
            return Err(ScheduleApplicationError::Invalid(errors));
        }

        let (mut schedule, kind, fields) = if let Some(existing) = &existing {
            let mut schedule = edited(existing, input, requester, now);
            apply_edit_rules(requester, existing, &mut schedule)?;
            let fields = existing.changed_fields(&schedule);
            if fields.is_empty() {
                // An edit that changes nothing keeps nothing, for the
                // person as for an agent: no new version, no record.
                return Ok(existing.clone());
            }
            (schedule, ChangeKind::Edited, fields)
        } else {
            let mut schedule = created(input, requester, now);
            schedule.reviewed_scope = reviewed_scope;
            (schedule, ChangeKind::Made, Vec::new())
        };
        schedule.mark_handled_through(now);
        schedule.recompute_next_due(now, &zone);
        self.keep(&schedule, kind, &fields, now)?;
        Ok(schedule)
    }

    /// The stored schedule, when `expected_version` still names its version.
    /// A schedule that is gone is a conflict for a requester that names a
    /// version, and not found for one that does not.
    fn current(
        &self,
        id: ScheduleId,
        expected_version: Option<u32>,
    ) -> Result<Schedule, ScheduleApplicationError> {
        let Some(schedule) = self.store.get(id)? else {
            return Err(match expected_version {
                Some(_) => ScheduleApplicationError::Conflict(ConflictReason::Deleted),
                None => not_found(id),
            });
        };
        if expected_version.is_some_and(|version| version != schedule.version) {
            return Err(ScheduleApplicationError::Conflict(ConflictReason::Changed));
        }
        Ok(schedule)
    }

    /// An agent works only on what the host says is in its reach; the person
    /// works on everything. The tree is read once for the whole request.
    fn reach_of(&self, requester: &Requester) -> Reach<'_> {
        Reach {
            scope: requester.agent_id().map(|agent| (agent, self.reach.view())),
        }
    }

    fn keep(
        &self,
        schedule: &Schedule,
        kind: ChangeKind,
        fields: &[&str],
        now: kernel::Timestamp,
    ) -> Result<(), ScheduleApplicationError> {
        let change = ScheduleChange {
            schedule_id: schedule.id,
            at: now,
            changer: schedule.last_changer.clone(),
            kind,
            fields: fields.iter().map(|field| (*field).to_owned()).collect(),
        };
        let limits = SaveLimits {
            cap: self.cap.cap(),
            per_agent_cap: self.agent_cap.per_agent_cap(),
        };
        self.store
            .save_change(schedule, &change, limits)
            .map_err(name_rule)
    }

    fn target_errors(&self, target: &Target) -> Vec<FieldError> {
        match target {
            Target::Agent(agent_id) if self.targets.is_archived(*agent_id) => vec![FieldError {
                field: TARGET_FIELD,
                rule: Rule::TargetArchived,
            }],
            Target::Agent(agent_id) if self.targets.exists(*agent_id) => Vec::new(),
            Target::Agent(_) => vec![FieldError {
                field: TARGET_FIELD,
                rule: Rule::TargetMissing,
            }],
            Target::NewTemp(template) => self.template_errors(template),
        }
    }

    /// An agent that is there and cannot read the memory cannot review it.
    fn reader_error(&self, scope: &ReviewedScope, target: &Target) -> Option<FieldError> {
        let Target::Agent(agent) = target else {
            return None;
        };
        let can_review = !self.targets.exists(*agent) || self.memories.is_read_by(scope, *agent);
        (!can_review).then_some(FieldError {
            field: TARGET_FIELD,
            rule: Rule::CannotReview,
        })
    }

    /// A review does not go on while its agent cannot read the memory, as after
    /// a move or while the team is archived.
    fn refuse_lost_reader(&self, schedule: &Schedule) -> Result<(), ScheduleApplicationError> {
        let scope = schedule.reviewed_scope.as_ref();
        match scope.and_then(|scope| self.reader_error(scope, &schedule.target)) {
            Some(error) => Err(ScheduleApplicationError::Invalid(vec![error])),
            None => Ok(()),
        }
    }

    /// A schedule does not go on while the agent it follows, or the parent of
    /// its new temp, is archived (0044/FR-002).
    fn refuse_archived_followed(
        &self,
        schedule: &Schedule,
    ) -> Result<(), ScheduleApplicationError> {
        let archived = match &schedule.target {
            Target::Agent(agent_id) => self.targets.is_archived(*agent_id),
            Target::NewTemp(template) => {
                self.parents.standing(template.parent) == ParentStanding::Archived
            }
        };
        if archived {
            return Err(ScheduleApplicationError::SwitchRefused(
                SwitchRefusal::AgentArchived,
            ));
        }
        Ok(())
    }

    fn template_errors(&self, template: &TempTemplate) -> Vec<FieldError> {
        template_rule_errors(self.parents.as_ref(), self.commands.as_ref(), template)
    }

    /// Switches a schedule on or off. Off clears the next due time. On is
    /// refused for a once schedule whose time has passed and for a schedule
    /// with a broken-field off reason, until the person edits it; a switch on
    /// moves the anchor and makes no run for the time it was off. The person
    /// alone switches on an office-off schedule, and that clears its reason;
    /// an agent never does, and never switches on a schedule of the person.
    /// The person's switch off of an agent-made schedule is office-off, so
    /// the agent cannot undo it; an agent's own switch off is not. A switch
    /// to the state the schedule has keeps nothing.
    ///
    /// # Errors
    /// `NotFound`, `Conflict`, `OutOfReach`, `SwitchRefused`, `Storage`.
    pub fn switch(
        &self,
        requester: &Requester,
        expected_version: Option<u32>,
        id: ScheduleId,
        on: bool,
    ) -> Result<Switched, ScheduleApplicationError> {
        let mut schedule = self.current(id, expected_version)?;
        self.reach_of(requester)
            .require(&schedule.target, &schedule.maker)?;
        refuse_agent_change_of_review(requester, &schedule)?;
        if on && requester.agent_id().is_some() {
            // Refused also when the schedule is already on: an agent never
            // switches a schedule of the person on (FR-003).
            refuse_agent_switch_on(&schedule)?;
        }
        if schedule.switched_on == on {
            return Ok(Switched {
                schedule,
                kept: false,
            });
        }
        let now = self.clock.now();
        let zone = self.zone.current();
        if on {
            self.refuse_archived_followed(&schedule)?;
            refuse_broken_field(&schedule)?;
            self.refuse_lost_agent(&schedule)?;
            self.refuse_lost_reader(&schedule)?;
            schedule.off_reason = None;
            schedule.anchor = now;
            schedule.mark_handled_through(now);
            if matches!(schedule.repeat, Repeat::Once { .. })
                && schedule.next_due(now, &zone).is_none()
            {
                return Err(ScheduleApplicationError::SwitchRefused(
                    SwitchRefusal::OnceTimePassed,
                ));
            }
        }
        schedule.switched_on = on;
        if !on && requester.agent_id().is_none() && schedule.maker.agent_id().is_some() {
            schedule.off_reason = Some(OffReason::SwitchedOffByPerson);
        }
        schedule.last_changer = requester.as_changer();
        schedule.version += 1;
        schedule.recompute_next_due(now, &zone);
        let kind = if on {
            ChangeKind::SwitchedOn
        } else {
            ChangeKind::SwitchedOff
        };
        self.keep(&schedule, kind, &[SWITCH_FIELD], now)?;
        Ok(Switched {
            schedule,
            kept: true,
        })
    }

    /// The changes of the schedule, newest first.
    ///
    /// # Errors
    /// `NotFound`, `Storage`.
    pub fn changes(&self, id: ScheduleId) -> Result<Vec<ScheduleChange>, ScheduleApplicationError> {
        self.get(id)?;
        self.store.changes(id)
    }

    /// The last 20 runs of the schedule, newest first.
    ///
    /// # Errors
    /// `NotFound`, `Storage`.
    pub fn history(&self, id: ScheduleId) -> Result<Vec<ScheduleRun>, ScheduleApplicationError> {
        self.get(id)?;
        self.store.history(id)
    }

    /// Removes the schedule, its history, and its changes. The action record,
    /// a waiting directive, and a run in progress are not touched. An agent
    /// does not delete an office-off schedule: the person decides on it.
    ///
    /// # Errors
    /// `NotFound`, `Conflict`, `OutOfReach`, `DeleteRefused`, `Storage`.
    pub fn delete(
        &self,
        requester: &Requester,
        expected_version: Option<u32>,
        id: ScheduleId,
    ) -> Result<(), ScheduleApplicationError> {
        let schedule = self.current(id, expected_version)?;
        self.reach_of(requester)
            .require(&schedule.target, &schedule.maker)?;
        refuse_agent_change_of_review(requester, &schedule)?;
        refuse_agent_delete_of_office_off(requester, &schedule)?;
        // The stored version is checked again in the delete itself, so a
        // change between the read and the delete is a conflict.
        if self.store.delete(id, Some(schedule.version))? {
            Ok(())
        } else {
            Err(ScheduleApplicationError::Conflict(ConflictReason::Deleted))
        }
    }
}

/// What a requester reaches, from one view of the tree.
struct Reach<'a> {
    /// The agent and the view for it; `None` for the person, who reaches all.
    scope: Option<(AgentId, Box<dyn ReachView + 'a>)>,
}

impl Reach<'_> {
    fn allows(&self, target: &Target, maker: &Actor) -> bool {
        self.scope
            .as_ref()
            .is_none_or(|(agent, view)| view.reaches(*agent, target, maker))
    }

    fn require(&self, target: &Target, maker: &Actor) -> Result<(), ScheduleApplicationError> {
        if self.allows(target, maker) {
            Ok(())
        } else {
            Err(ScheduleApplicationError::OutOfReach)
        }
    }
}

impl ScheduleService {
    /// No requester switches on a schedule whose target or parent is gone: an
    /// office-off reason (an imported schedule) stays when the agent is lost,
    /// so the loss is checked again here (0061).
    fn refuse_lost_agent(&self, schedule: &Schedule) -> Result<(), ScheduleApplicationError> {
        let refusal = match &schedule.target {
            Target::Agent(target) if !self.targets.exists(*target) => SwitchRefusal::TargetDeleted,
            Target::NewTemp(template)
                if self.parents.standing(template.parent) == ParentStanding::Missing =>
            {
                SwitchRefusal::ParentRemoved
            }
            Target::Agent(_) | Target::NewTemp(_) => return Ok(()),
        };
        Err(ScheduleApplicationError::SwitchRefused(refusal))
    }
}

/// No requester switches on a schedule whose off reason names a broken field.
fn refuse_broken_field(schedule: &Schedule) -> Result<(), ScheduleApplicationError> {
    match schedule.off_reason {
        Some(reason) if !reason.is_office_off() => {
            Err(ScheduleApplicationError::SwitchRefused(reason.into()))
        }
        _ => Ok(()),
    }
}

/// An agent never switches on a schedule of the person or an office-off one.
fn refuse_agent_switch_on(schedule: &Schedule) -> Result<(), ScheduleApplicationError> {
    if schedule.maker.agent_id().is_none() {
        return Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::MakerIsPerson,
        ));
    }
    match schedule.off_reason {
        Some(reason) if reason.is_office_off() => Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::OfficeOff,
        )),
        _ => Ok(()),
    }
}

/// The rules of an edit through a save, by who edits.
fn apply_edit_rules(
    requester: &Requester,
    existing: &Schedule,
    edited: &mut Schedule,
) -> Result<(), ScheduleApplicationError> {
    if requester.agent_id().is_some() {
        apply_agent_edit_rules(existing, edited)
    } else {
        keep_person_switch_off(existing, edited);
        Ok(())
    }
}

/// What an agent's edit may not do through a save. It does not switch a
/// schedule on that it may not switch on, and it does not clear an office-off
/// reason. An edit of the target (the template of a new temp included) or the
/// text of a schedule of the person switches it off, for the person to
/// confirm; the reason is set also when the schedule is already off, unless
/// the schedule already has an office-off reason.
fn apply_agent_edit_rules(
    existing: &Schedule,
    edited: &mut Schedule,
) -> Result<(), ScheduleApplicationError> {
    if edited.switched_on && !existing.switched_on {
        refuse_agent_switch_on(existing)?;
    }
    if existing.off_reason.is_some_and(OffReason::is_office_off) {
        edited.off_reason = existing.off_reason;
    }
    let person_made = existing.maker.agent_id().is_none();
    if person_made && edited.off_reason.is_none() && existing.directive_changed(edited) {
        edited.switched_on = false;
        edited.off_reason = Some(OffReason::ChangedByAgent);
    }
    Ok(())
}

/// The person's edit that leaves a schedule off keeps its office-off reason,
/// and an edit that switches a running agent-made schedule off gives the
/// reason a switch off by the person gives, so an agent cannot switch it on.
/// A broken-field reason clears, as the edit is the fix.
fn keep_person_switch_off(existing: &Schedule, edited: &mut Schedule) {
    if edited.switched_on {
        return;
    }
    if existing.off_reason.is_some_and(OffReason::is_office_off) {
        edited.off_reason = existing.off_reason;
    } else if existing.switched_on && existing.maker.agent_id().is_some() {
        edited.off_reason = Some(OffReason::SwitchedOffByPerson);
    }
}

/// Only the person changes the schedule of a memory review (0101/FR-010).
fn refuse_agent_change_of_review(
    requester: &Requester,
    schedule: &Schedule,
) -> Result<(), ScheduleApplicationError> {
    if requester.agent_id().is_some() && schedule.reviewed_scope.is_some() {
        return Err(ScheduleApplicationError::ReviewIsThePersons);
    }
    Ok(())
}

/// An agent does not delete a schedule that the office switched off by a
/// policy, because the person has not looked at it yet.
fn refuse_agent_delete_of_office_off(
    requester: &Requester,
    schedule: &Schedule,
) -> Result<(), ScheduleApplicationError> {
    match schedule.off_reason {
        Some(reason) if requester.agent_id().is_some() && reason.is_office_off() => {
            Err(ScheduleApplicationError::DeleteRefused { reason })
        }
        _ => Ok(()),
    }
}

/// The parent, the command, and the folder, each named with its rule; a
/// blank value has the blank rule and no other. The make of a schedule and
/// the check before each run of an agent-made one both judge by this.
#[must_use]
pub fn template_rule_errors(
    parents: &dyn ParentCheck,
    commands: &dyn CommandCheck,
    template: &TempTemplate,
) -> Vec<FieldError> {
    let blanks = validate_template(template);
    let blank = |field: &str| blanks.iter().find(|error| error.field == field).copied();
    let command =
        blank(TEMP_COMMAND_FIELD).or_else(|| command_error(commands, &template.cli_command));
    let folder = blank(TEMP_FOLDER_FIELD).or_else(|| folder_error(&template.working_folder));
    [parent_error(parents, template.parent), command, folder]
        .into_iter()
        .flatten()
        .collect()
}

fn parent_error(parents: &dyn ParentCheck, parent: AgentId) -> Option<FieldError> {
    let rule = match parents.standing(parent) {
        ParentStanding::TeamLead => return None,
        ParentStanding::NotTeamLead => Rule::ParentNotTeamLead,
        ParentStanding::Missing => Rule::ParentMissing,
        ParentStanding::Archived => Rule::ParentArchived,
    };
    Some(FieldError {
        field: PARENT_FIELD,
        rule,
    })
}

fn command_error(commands: &dyn CommandCheck, command: &str) -> Option<FieldError> {
    let reason = commands.check(command).err()?;
    Some(FieldError {
        field: TEMP_COMMAND_FIELD,
        rule: Rule::CommandRefused { reason },
    })
}

fn folder_error(folder: &str) -> Option<FieldError> {
    (!Path::new(folder).is_dir()).then_some(FieldError {
        field: TEMP_FOLDER_FIELD,
        rule: Rule::FolderMissing,
    })
}

fn created(input: SaveInput, maker: &Requester, now: kernel::Timestamp) -> Schedule {
    Schedule {
        id: ScheduleId::generate(),
        name: input.name,
        text: input.text,
        target: input.target,
        repeat: input.repeat,
        switched_on: input.switched_on,
        anchor: now,
        next_due: None,
        last_handled_due: None,
        last_missed: None,
        off_reason: None,
        notified_since_success: false,
        last_temp: None,
        reviewed_scope: None,
        maker: maker.clone(),
        last_changer: maker.as_changer(),
        version: FIRST_VERSION,
    }
}

fn edited(
    existing: &Schedule,
    input: SaveInput,
    changer: &Requester,
    now: kernel::Timestamp,
) -> Schedule {
    let anchor_moves =
        existing.repeat != input.repeat || (input.switched_on && !existing.switched_on);
    // A last temp belongs to a new-temp schedule only.
    let last_temp = match input.target {
        Target::NewTemp(_) => existing.last_temp.clone(),
        Target::Agent(_) => None,
    };
    Schedule {
        name: input.name,
        text: input.text,
        target: input.target,
        last_temp,
        repeat: input.repeat,
        switched_on: input.switched_on,
        anchor: if anchor_moves { now } else { existing.anchor },
        off_reason: None,
        last_changer: changer.as_changer(),
        version: existing.version + 1,
        ..existing.clone()
    }
}

/// The store names a taken name as a plain error; the person sees it as the
/// rule of the `name` field.
fn name_rule(error: ScheduleApplicationError) -> ScheduleApplicationError {
    match error {
        ScheduleApplicationError::NameTaken { .. } => {
            ScheduleApplicationError::Invalid(vec![FieldError {
                field: NAME_FIELD,
                rule: Rule::NameTaken,
            }])
        }
        other => other,
    }
}

fn not_found(id: ScheduleId) -> ScheduleApplicationError {
    ScheduleApplicationError::NotFound(format!("schedule {id} does not exist"))
}

#[cfg(test)]
#[path = "schedule_service.tests.rs"]
mod tests;
