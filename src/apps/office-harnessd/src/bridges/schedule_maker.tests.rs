// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{ScheduleId, Timestamp};
use schedule_application::common::interfaces::ParentStanding;
use schedule_domain::{Actor, Changer, Repeat, Target, TempTemplate};

use super::*;

const CEO: u128 = 1;
const LEAD: u128 = 2;
const MEMBER: u128 = 3;
const OTHER_LEAD: u128 = 4;
const OTHER_MEMBER: u128 = 5;
const EVERY_FOUR_HOURS: u32 = 4;

const EVERYONE_HERE: Presence = Presence {
    maker: true,
    maker_archived: false,
    followed: true,
};

fn id(number: u128) -> AgentId {
    AgentId::from_u128(number)
}

fn row(agent: u128, role: Role, parent: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: id(agent),
        name: format!("agent {agent}"),
        role: Some(role),
        parent_agent_id: parent.map(id),
        team_id: None,
    }
}

fn tree() -> Vec<TreeRow> {
    vec![
        row(CEO, Role::Ceo, None),
        row(LEAD, Role::Lead, Some(CEO)),
        row(MEMBER, Role::Member, Some(LEAD)),
        row(OTHER_LEAD, Role::Lead, Some(CEO)),
        row(OTHER_MEMBER, Role::Member, Some(OTHER_LEAD)),
    ]
}

fn made_by(maker: Actor, target: Target) -> Schedule {
    Schedule {
        id: ScheduleId::generate(),
        name: "nightly".to_owned(),
        text: "check".to_owned(),
        target,
        repeat: Repeat::EveryHours {
            hours: EVERY_FOUR_HOURS,
        },
        switched_on: true,
        anchor: Timestamp::from_unix_millis(0),
        next_due: None,
        last_handled_due: None,
        last_missed: None,
        off_reason: None,
        notified_since_success: false,
        last_temp: None,
        reviewed_scope: None,
        last_changer: Changer::Person,
        version: 1,
        maker,
    }
}

fn agent(number: u128) -> Actor {
    Actor::Agent {
        id: id(number),
        name: "any name".to_owned(),
    }
}

fn new_temp_under(parent: u128) -> Target {
    Target::NewTemp(TempTemplate {
        parent: id(parent),
        cli_command: "claude".to_owned(),
        working_folder: std::env::temp_dir().display().to_string(),
        own_worktree: false,
    })
}

fn loss(schedule: &Schedule, rows: &[TreeRow], present: Presence) -> Option<OffReason> {
    loss_of_standing(rows, schedule, present).map(|loss| loss.reason)
}

#[test]
fn a_maker_that_is_a_lead_over_its_target_stands() {
    let schedule = made_by(agent(LEAD), Target::Agent(id(MEMBER)));

    assert_eq!(loss(&schedule, &tree(), EVERYONE_HERE), None);
}

#[test]
fn a_new_temp_under_the_maker_itself_stands() {
    let schedule = made_by(agent(LEAD), new_temp_under(LEAD));

    assert_eq!(loss(&schedule, &tree(), EVERYONE_HERE), None);
}

#[test]
fn a_schedule_of_the_person_is_never_judged_by_a_maker() {
    let schedule = made_by(Actor::Person, Target::Agent(id(OTHER_MEMBER)));
    let nobody = Presence {
        maker: false,
        maker_archived: false,
        followed: true,
    };

    assert_eq!(loss(&schedule, &[], nobody), None);
}

#[test]
fn a_maker_that_is_gone_gives_the_maker_gone_reason_before_any_other() {
    let schedule = made_by(agent(LEAD), Target::Agent(id(MEMBER)));
    let gone = Presence {
        maker: false,
        maker_archived: false,
        followed: false,
    };

    assert_eq!(loss(&schedule, &[], gone), Some(OffReason::MakerGone));
}

#[test]
fn a_maker_that_lost_its_place_or_became_a_member_gives_the_role_reason() {
    let schedule = made_by(agent(LEAD), Target::Agent(id(MEMBER)));
    let unplaced: Vec<TreeRow> = tree()
        .into_iter()
        .filter(|row| row.agent_id != id(LEAD))
        .collect();
    let mut demoted = tree();
    demoted[1].role = Some(Role::Member);

    assert_eq!(
        loss(&schedule, &unplaced, EVERYONE_HERE),
        Some(OffReason::MakerRole)
    );
    assert_eq!(
        loss(&schedule, &demoted, EVERYONE_HERE),
        Some(OffReason::MakerRole)
    );
}

#[test]
fn a_target_moved_out_of_the_subtree_gives_the_subtree_reason() {
    let schedule = made_by(agent(LEAD), Target::Agent(id(MEMBER)));
    let mut moved = tree();
    moved[2].parent_agent_id = Some(id(OTHER_LEAD));

    assert_eq!(
        loss(&schedule, &moved, EVERYONE_HERE),
        Some(OffReason::OutOfSubtree)
    );
}

#[test]
fn a_new_temp_parent_moved_out_of_the_subtree_gives_the_subtree_reason() {
    let schedule = made_by(agent(CEO), new_temp_under(LEAD));
    let mut moved = tree();
    moved[1].parent_agent_id = None;

    assert_eq!(
        loss(&schedule, &moved, EVERYONE_HERE),
        Some(OffReason::OutOfSubtree)
    );
}

#[test]
fn a_maker_that_is_archived_gives_the_archived_reason_before_the_role_reason() {
    let schedule = made_by(agent(LEAD), Target::Agent(id(MEMBER)));
    let archived_maker = Presence {
        maker: true,
        maker_archived: true,
        followed: true,
    };
    let without_maker: Vec<TreeRow> = tree()
        .into_iter()
        .filter(|row| row.agent_id != id(LEAD))
        .collect();

    assert_eq!(
        loss(&schedule, &without_maker, archived_maker),
        Some(OffReason::AgentArchived)
    );
}

#[test]
fn a_target_that_is_gone_is_left_to_the_switch_off_for_a_removed_target() {
    let schedule = made_by(agent(LEAD), Target::Agent(id(MEMBER)));
    let without_target = Presence {
        maker: true,
        maker_archived: false,
        followed: false,
    };
    let rows: Vec<TreeRow> = tree()
        .into_iter()
        .filter(|row| row.agent_id != id(MEMBER))
        .collect();

    assert_eq!(loss(&schedule, &rows, without_target), None);
}

#[test]
fn the_ids_decide_not_the_names() {
    let renamed = Actor::Agent {
        id: id(OTHER_LEAD),
        name: "agent 2".to_owned(),
    };
    let schedule = made_by(renamed, Target::Agent(id(MEMBER)));

    assert_eq!(
        loss(&schedule, &tree(), EVERYONE_HERE),
        Some(OffReason::OutOfSubtree)
    );
}

struct FakeParents(ParentStanding);

impl ParentCheck for FakeParents {
    fn standing(&self, _agent_id: AgentId) -> ParentStanding {
        self.0
    }
}

struct FakeCommands(Result<(), &'static str>);

impl CommandCheck for FakeCommands {
    fn check(&self, _command: &str) -> Result<(), &'static str> {
        self.0
    }
}

fn template_loss_with(
    standing: ParentStanding,
    command: Result<(), &'static str>,
    schedule: &Schedule,
) -> Option<Loss> {
    template_loss(&FakeParents(standing), &FakeCommands(command), schedule)
}

fn template_in(folder: &str) -> Target {
    Target::NewTemp(TempTemplate {
        parent: id(LEAD),
        cli_command: "claude".to_owned(),
        working_folder: folder.to_owned(),
        own_worktree: false,
    })
}

#[test]
fn a_template_that_still_passes_the_rules_of_the_make_stands() {
    let schedule = made_by(agent(CEO), new_temp_under(LEAD));

    assert_eq!(
        template_loss_with(ParentStanding::TeamLead, Ok(()), &schedule),
        None
    );
}

#[test]
fn a_parent_that_is_no_team_lead_names_the_parent() {
    let schedule = made_by(agent(CEO), new_temp_under(LEAD));

    assert_eq!(
        template_loss_with(ParentStanding::NotTeamLead, Ok(()), &schedule),
        Some(PARENT_NOT_LEAD)
    );
}

#[test]
fn a_parent_that_is_gone_is_left_to_the_switch_off_for_a_removed_parent() {
    let schedule = made_by(agent(CEO), new_temp_under(LEAD));

    assert_eq!(
        template_loss_with(ParentStanding::Missing, Ok(()), &schedule),
        None
    );
}

#[test]
fn a_command_the_rule_refuses_names_the_command() {
    let schedule = made_by(agent(CEO), new_temp_under(LEAD));

    assert_eq!(
        template_loss_with(ParentStanding::TeamLead, Err("unreadable"), &schedule),
        Some(COMMAND_REFUSED)
    );
}

#[test]
fn a_folder_that_does_not_exist_names_the_folder() {
    let schedule = made_by(agent(CEO), template_in("/no/such/folder/for/the/test"));

    assert_eq!(
        template_loss_with(ParentStanding::TeamLead, Ok(()), &schedule),
        Some(FOLDER_MISSING)
    );
}

#[test]
fn every_part_of_a_refused_template_gives_the_template_reason() {
    for loss in [PARENT_NOT_LEAD, COMMAND_REFUSED, FOLDER_MISSING] {
        assert_eq!(loss.reason, OffReason::TemplateRefused);
        assert!(is_loss_notice(loss.notice));
    }
}

#[test]
fn a_schedule_of_the_person_and_an_agent_target_have_no_template_to_judge() {
    let persons = made_by(Actor::Person, template_in("/no/such/folder/for/the/test"));
    let targeted = made_by(agent(LEAD), Target::Agent(id(MEMBER)));

    assert_eq!(
        template_loss_with(ParentStanding::NotTeamLead, Err("bad"), &persons),
        None
    );
    assert_eq!(
        template_loss_with(ParentStanding::NotTeamLead, Err("bad"), &targeted),
        None
    );
}
