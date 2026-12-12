// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Mutex, MutexGuard, PoisonError};

use hierarchy_domain::value_objects::Role;
use kernel::{AgentId, Timestamp};

use super::*;
use crate::common::interfaces::{TreeExclusion, TreeSnapshot};

const WEB: u128 = 10;
const API: u128 = 20;

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn never_called() -> ! {
    panic!("not used in these tests")
}

fn team(id: u128, name: &str) -> Team {
    Team::stored(
        TeamId::from_u128(id),
        TeamName::parse(name).expect("a team name"),
        None,
        AgentId::from_u128(id),
        Timestamp::from_unix_millis(0),
    )
}

/// The teams web and api in memory; a rename writes into them.
struct MemoryTeams {
    teams: Mutex<Vec<Team>>,
    tree_writes: Mutex<()>,
}

impl MemoryTeams {
    fn name_of(&self, id: u128) -> String {
        locked(&self.teams)
            .iter()
            .find(|team| team.id() == TeamId::from_u128(id))
            .map(|team| team.name().display().to_owned())
            .expect("the team")
    }
}

impl HierarchyStore for MemoryTeams {
    fn snapshot(&self) -> Result<TreeSnapshot, HierarchyApplicationError> {
        Ok(TreeSnapshot {
            rows: Vec::new(),
            teams: locked(&self.teams).clone(),
        })
    }

    fn tree_exclusion(&self) -> TreeExclusion<'_> {
        TreeExclusion::new(&self.tree_writes)
    }

    fn team_name_taken(&self, key: &str) -> Result<bool, HierarchyApplicationError> {
        Ok(locked(&self.teams)
            .iter()
            .any(|team| team.name().key() == key))
    }

    fn save_team_and_place_lead_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _team: &Team,
        _parent_agent_id: Option<AgentId>,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn delete_team_and_unplace_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _team_id: TeamId,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn place_agent(
        &self,
        _agent_id: AgentId,
        _role: Option<Role>,
        _parent_agent_id: Option<AgentId>,
        _team_id: Option<TeamId>,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn team_name_of(
        &self,
        _team_id: TeamId,
    ) -> Result<Option<TeamName>, HierarchyApplicationError> {
        never_called()
    }
}

impl TeamNameStore for MemoryTeams {
    fn rename_team_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        team_id: TeamId,
        name: &TeamName,
    ) -> Result<(), HierarchyApplicationError> {
        let mut teams = locked(&self.teams);
        let renamed = teams
            .iter_mut()
            .find(|team| team.id() == team_id)
            .expect("the team");
        *renamed = Team::stored(
            renamed.id(),
            name.clone(),
            renamed.project_id(),
            renamed.lead_agent_id(),
            renamed.created_at(),
        );
        Ok(())
    }
}

fn handler() -> (RenameTeamHandler, Arc<MemoryTeams>) {
    let teams = Arc::new(MemoryTeams {
        teams: Mutex::new(vec![team(WEB, "Web"), team(API, "Api")]),
        tree_writes: Mutex::new(()),
    });
    (
        RenameTeamHandler::new(
            Arc::clone(&teams) as Arc<dyn HierarchyStore>,
            Arc::clone(&teams) as Arc<dyn TeamNameStore>,
        ),
        teams,
    )
}

fn rename(name: &str, expected_name: &str) -> RenameTeamRequest {
    RenameTeamRequest {
        team_id: TeamId::from_u128(WEB),
        name: name.to_owned(),
        expected_name: expected_name.to_owned(),
    }
}

#[test]
fn a_trimmed_name_of_64_characters_is_stored() {
    let (handler, teams) = handler();
    let long_name = "w".repeat(64);

    let renamed = handler
        .handle(&rename(&format!(" {long_name}  "), "Web"))
        .expect("rename");

    assert_eq!(renamed.name().display(), long_name);
    assert_eq!(teams.name_of(WEB), long_name);
}

#[test]
fn a_name_of_one_character_and_the_own_name_in_another_case_are_stored() {
    let (handler, teams) = handler();

    handler.handle(&rename("WEB", "Web")).expect("own name");
    handler.handle(&rename("W", "WEB")).expect("one character");

    assert_eq!(teams.name_of(WEB), "W");
}

#[test]
fn an_empty_long_or_taken_name_names_its_rule_and_changes_nothing() {
    let (handler, teams) = handler();

    let rules =
        [" ", &"w".repeat(65), "API"].map(|name| match handler.handle(&rename(name, "Web")) {
            Err(TeamRenameRefusal::Name { rule, .. }) => rule,
            other => panic!("expected a name refusal, got {other:?}"),
        });

    assert_eq!(rules, [NameRule::Empty, NameRule::TooLong, NameRule::Taken]);
    assert_eq!(teams.name_of(WEB), "Web");
}

#[test]
fn a_stale_expected_name_answers_the_current_name() {
    let (handler, teams) = handler();

    let refusal = handler
        .handle(&rename("Frontend", "Old web"))
        .expect_err("stale");

    assert_eq!(
        refusal,
        TeamRenameRefusal::Stale {
            current: "Web".to_owned()
        }
    );
    assert_eq!(teams.name_of(WEB), "Web");
}

#[test]
fn a_gone_team_is_not_found() {
    let (handler, _) = handler();
    let mut gone = rename("Other", "Web");
    gone.team_id = TeamId::from_u128(99);

    let refusal = handler.handle(&gone).expect_err("gone");

    assert!(matches!(
        refusal,
        TeamRenameRefusal::Other(HierarchyApplicationError::NotFound(_))
    ));
}
