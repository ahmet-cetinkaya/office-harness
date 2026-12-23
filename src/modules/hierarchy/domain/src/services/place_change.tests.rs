// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use kernel::{AgentId, ProjectId, Timestamp};

use crate::entities::{Team, TeamId};
use crate::services::hold::{Hold, HoldScope, HoldSetter};
use crate::services::tree_rules::TreeRow;
use crate::value_objects::{Role, TeamName};

use super::{PlaceChange, apply_place_change, covered_by, kept_holds, lead_candidates};

fn team_id(v: u128) -> TeamId {
    TeamId::from_u128(v)
}

fn agent_id(v: u128) -> AgentId {
    AgentId::from_u128(v)
}

fn project_id(v: u128) -> ProjectId {
    ProjectId::from_uuid_text(&format!("{v:032x}")).unwrap()
}

fn row(
    agent_id: AgentId,
    name: &str,
    role: Option<Role>,
    parent_agent_id: Option<AgentId>,
    team_id: Option<TeamId>,
) -> TreeRow {
    TreeRow {
        agent_id,
        name: name.to_owned(),
        role,
        parent_agent_id,
        team_id,
    }
}

struct Fixture {
    ceo: AgentId,
    web_team: TeamId,
    w_lead: AgentId,
    w1: AgentId,
    w2: AgentId,
    t: AgentId,
    api_team: TeamId,
    a_lead: AgentId,
    a1: AgentId,
    u: AgentId,
    _tu: AgentId,
    rows: Vec<TreeRow>,
    teams: Vec<Team>,
    temps: HashSet<AgentId>,
}

fn fixture() -> Fixture {
    let ceo = agent_id(1);
    let web_team = team_id(10);
    let w_lead = agent_id(2);
    let w1 = agent_id(3);
    let w2 = agent_id(4);
    let t = agent_id(5);

    let api_team = team_id(20);
    let a_lead = agent_id(6);
    let a1 = agent_id(7);

    let u = agent_id(8);
    let tu = agent_id(9);

    let rows = vec![
        row(ceo, "CEO", Some(Role::Ceo), None, None),
        row(w_lead, "WLead", Some(Role::Lead), Some(ceo), Some(web_team)),
        row(w1, "W1", Some(Role::Member), Some(w_lead), Some(web_team)),
        row(w2, "W2", Some(Role::Member), Some(w_lead), Some(web_team)),
        // A temp is stored as a member of its parent's team.
        row(t, "T", Some(Role::Member), Some(w1), Some(web_team)),
        row(a_lead, "ALead", Some(Role::Lead), Some(ceo), Some(api_team)),
        row(a1, "A1", Some(Role::Member), Some(a_lead), Some(api_team)),
        row(u, "U", None, None, None),
        row(tu, "TU", Some(Role::Member), Some(u), None),
    ];

    let teams = vec![
        Team::stored(
            web_team,
            TeamName::parse("web").unwrap(),
            Some(project_id(1)),
            w_lead,
            Timestamp::from_unix_millis(10),
        ),
        Team::stored(
            api_team,
            TeamName::parse("api").unwrap(),
            Some(project_id(2)),
            a_lead,
            Timestamp::from_unix_millis(20),
        ),
    ];

    let mut temps = HashSet::new();
    temps.insert(t);
    temps.insert(tu);

    Fixture {
        ceo,
        web_team,
        w_lead,
        w1,
        w2,
        t,
        api_team,
        a_lead,
        a1,
        u,
        _tu: tu,
        rows,
        teams,
        temps,
    }
}

#[test]
fn member_moves_to_another_team() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(f.api_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let r1 = new_rows.iter().find(|r| r.agent_id == f.w1).unwrap();
    assert_eq!(r1.role, Some(Role::Member));
    assert_eq!(r1.team_id, Some(f.api_team));
    assert_eq!(r1.parent_agent_id, Some(f.a_lead));

    let rt = new_rows.iter().find(|r| r.agent_id == f.t).unwrap();
    assert_eq!(rt.parent_agent_id, Some(f.w1)); // Temp T still under W1
}

#[test]
fn member_moves_to_no_team() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: None,
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let r1 = new_rows.iter().find(|r| r.agent_id == f.w1).unwrap();
    assert_eq!(r1.role, None);
    assert_eq!(r1.parent_agent_id, None);
    assert_eq!(r1.team_id, None);
    assert!(new_rows.iter().any(|r| r.agent_id == f.w1)); // row kept
}

#[test]
fn agent_without_a_role_moves_into_a_team() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.u,
        to_team: Some(f.web_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let ru = new_rows.iter().find(|r| r.agent_id == f.u).unwrap();
    assert_eq!(ru.role, Some(Role::Member));
    assert_eq!(ru.team_id, Some(f.web_team));
    assert_eq!(ru.parent_agent_id, Some(f.w_lead));
}

#[test]
fn move_refused_for_ceo() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.ceo,
        to_team: Some(f.api_team),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn move_refused_for_a_lead() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w_lead,
        to_team: Some(f.api_team),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn move_refused_for_a_temp() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.t,
        to_team: Some(f.api_team),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn move_refused_for_the_current_place() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(f.web_team),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());

    let change_u = PlaceChange::AgentMove {
        agent: f.u,
        to_team: None,
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change_u, &f.temps).is_err());
}

#[test]
fn move_refused_for_an_unknown_agent() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: agent_id(999),
        to_team: Some(f.web_team),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn move_refused_for_an_unknown_team() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(team_id(999)),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn team_move_changes_only_the_teams_project() {
    let f = fixture();
    let new_proj = project_id(99);
    let change = PlaceChange::TeamMove {
        team: f.web_team,
        to_project: Some(new_proj),
    };
    let (new_rows, new_teams) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    assert_eq!(new_rows, f.rows); // Agents unchanged
    let team_w = new_teams.iter().find(|t| t.id() == f.web_team).unwrap();
    assert_eq!(team_w.project_id(), Some(new_proj));
}

#[test]
fn team_move_refused_to_the_current_project() {
    let f = fixture();
    let change = PlaceChange::TeamMove {
        team: f.web_team,
        to_project: Some(project_id(1)),
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn lead_change_with_a_member_old_lead_stays() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.w1,
        old_lead_stays: true,
    };
    let (new_rows, new_teams) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let rw1 = new_rows.iter().find(|r| r.agent_id == f.w1).unwrap();
    assert_eq!(rw1.role, Some(Role::Lead));
    assert_eq!(rw1.parent_agent_id, Some(f.ceo));
    assert_eq!(rw1.team_id, Some(f.web_team));

    let r_old = new_rows.iter().find(|r| r.agent_id == f.w_lead).unwrap();
    assert_eq!(r_old.role, Some(Role::Member));
    assert_eq!(r_old.parent_agent_id, Some(f.w1));

    let team_w = new_teams.iter().find(|t| t.id() == f.web_team).unwrap();
    assert_eq!(team_w.lead_agent_id(), Some(f.w1));
}

#[test]
fn lead_change_old_lead_leaves() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.w1,
        old_lead_stays: false,
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let r_old = new_rows.iter().find(|r| r.agent_id == f.w_lead).unwrap();
    assert_eq!(r_old.role, None);
    assert_eq!(r_old.parent_agent_id, None);
    assert_eq!(r_old.team_id, None);
    assert!(new_rows.iter().any(|r| r.agent_id == f.w_lead)); // row kept

    let rt = new_rows.iter().find(|r| r.agent_id == f.t).unwrap();
    assert_eq!(rt.parent_agent_id, Some(f.w1)); // Temp T still under W1
}

#[test]
fn lead_change_with_an_agent_without_a_role_from_outside() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.u,
        old_lead_stays: true,
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let ru = new_rows.iter().find(|r| r.agent_id == f.u).unwrap();
    assert_eq!(ru.role, Some(Role::Lead));
    assert_eq!(ru.team_id, Some(f.web_team));
}

#[test]
fn lead_change_refused_for_the_ceo() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.ceo,
        old_lead_stays: true,
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn lead_change_refused_for_a_temp() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.t,
        old_lead_stays: true,
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn lead_change_refused_for_the_current_lead() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.w_lead,
        old_lead_stays: true,
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn lead_change_refused_for_a_lead_of_another_team() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.a_lead,
        old_lead_stays: true,
    };
    assert!(apply_place_change(&f.rows, &f.teams, &change, &f.temps).is_err());
}

#[test]
fn lead_change_with_no_ceo() {
    let mut f = fixture();
    f.rows.retain(|r| r.role != Some(Role::Ceo));
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.w1,
        old_lead_stays: true,
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let rw1 = new_rows.iter().find(|r| r.agent_id == f.w1).unwrap();
    assert_eq!(rw1.role, Some(Role::Lead));
    assert_eq!(rw1.parent_agent_id, None);
}

#[test]
fn lead_candidates_filters_correctly() {
    let f = fixture();
    let c = lead_candidates(&f.rows, f.web_team, &f.temps);
    assert!(c.contains(&f.w1));
    assert!(c.contains(&f.w2));
    assert!(c.contains(&f.u));
    assert!(!c.contains(&f.w_lead));
    assert!(!c.contains(&f.t));
    assert!(!c.contains(&f.a1)); // other team's member
}

#[test]
fn team_delete_keeps_rows_and_temps() {
    let f = fixture();
    let change = PlaceChange::TeamDelete { team: f.web_team };
    let (new_rows, new_teams) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    assert!(!new_teams.iter().any(|t| t.id() == f.web_team));

    let rw = new_rows.iter().find(|r| r.agent_id == f.w_lead).unwrap();
    assert_eq!(rw.role, None);
    assert_eq!(rw.parent_agent_id, None);
    assert_eq!(rw.team_id, None);

    let rt = new_rows.iter().find(|r| r.agent_id == f.t).unwrap();
    assert_eq!(rt.parent_agent_id, Some(f.w1)); // Temp T keeps parent W1
    assert_eq!(rt.team_id, None); // and its parent's team, which is gone
}

#[test]
fn a_lead_change_keeps_a_temp_under_its_parent_in_the_team() {
    let f = fixture();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.w2,
        old_lead_stays: true,
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let rt = new_rows.iter().find(|r| r.agent_id == f.t).unwrap();
    assert_eq!(
        (rt.role, rt.parent_agent_id, rt.team_id),
        (Some(Role::Member), Some(f.w1), Some(f.web_team))
    );
}

#[test]
fn a_moved_member_takes_its_temp_into_the_new_team() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(f.api_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let rt = new_rows.iter().find(|r| r.agent_id == f.t).unwrap();
    assert_eq!(
        (rt.parent_agent_id, rt.team_id),
        (Some(f.w1), Some(f.api_team))
    );
}

#[test]
fn a_member_moved_to_no_team_takes_its_temp_out_of_the_team() {
    let f = fixture();
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: None,
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let rt = new_rows.iter().find(|r| r.agent_id == f.t).unwrap();
    assert_eq!((rt.parent_agent_id, rt.team_id), (Some(f.w1), None));
}

#[test]
fn a_hand_made_cycle_of_temps_in_different_teams_ends_the_change() {
    let mut f = fixture();
    let (a, b, c) = (agent_id(30), agent_id(31), agent_id(32));
    f.rows.extend([
        row(a, "A", Some(Role::Member), Some(b), Some(f.web_team)),
        row(b, "B", Some(Role::Member), Some(c), Some(f.api_team)),
        row(c, "C", Some(Role::Member), Some(a), None),
    ]);
    f.temps.extend([a, b, c]);
    let change = PlaceChange::AgentMove {
        agent: f.w2,
        to_team: Some(f.api_team),
    };

    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let parents: Vec<_> = [a, b, c]
        .iter()
        .map(|id| {
            new_rows
                .iter()
                .find(|r| r.agent_id == *id)
                .unwrap()
                .parent_agent_id
        })
        .collect();
    assert_eq!(parents, vec![Some(b), Some(c), Some(a)]);
}

#[test]
fn kept_holds_member_moved_out() {
    let f = fixture();
    let holds = vec![Hold {
        scope: HoldScope::Agent(f.w_lead),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(100),
        reason: Some("lead hold".to_owned()),
    }];
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(f.api_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let now = Timestamp::from_unix_millis(200);
    let kept = kept_holds(&f.rows, &new_rows, &holds, now);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].agent_id, f.w1);
    assert_eq!(kept[0].since, now);
    assert_eq!(
        kept[0].reason.as_deref(),
        Some("lead hold; kept on a change of place")
    );
}

#[test]
fn kept_holds_empty_reason() {
    let f = fixture();
    let holds = vec![Hold {
        scope: HoldScope::Agent(f.w_lead),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(100),
        reason: Some(String::new()),
    }];
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(f.api_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let now = Timestamp::from_unix_millis(200);
    let kept = kept_holds(&f.rows, &new_rows, &holds, now);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].reason.as_deref(), Some("kept on a change of place"));
}

#[test]
fn kept_holds_own_hold_or_office_hold() {
    let f = fixture();
    let holds = vec![
        Hold {
            scope: HoldScope::Agent(f.w1),
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(100),
            reason: Some("own hold".to_owned()),
        },
        Hold {
            scope: HoldScope::Office,
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(100),
            reason: Some("office".to_owned()),
        },
    ];
    let change = PlaceChange::AgentMove {
        agent: f.w1,
        to_team: Some(f.api_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let kept = kept_holds(&f.rows, &new_rows, &holds, Timestamp::from_unix_millis(200));
    assert_eq!(kept, Vec::new());
}

#[test]
fn kept_holds_team_delete_lead_held_iterative() {
    let f = fixture();
    let holds = vec![Hold {
        scope: HoldScope::Agent(f.w_lead),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(100),
        reason: Some("lead hold".to_owned()),
    }];
    let change = PlaceChange::TeamDelete { team: f.web_team };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let now = Timestamp::from_unix_millis(200);
    let kept = kept_holds(&f.rows, &new_rows, &holds, now);
    assert!(kept.iter().any(|k| k.agent_id == f.w1));
    assert!(kept.iter().any(|k| k.agent_id == f.w2));
    assert!(!kept.iter().any(|k| k.agent_id == f.t));
}

#[test]
fn covered_by_moved_under_held_lead() {
    let f = fixture();
    let holds = vec![Hold {
        scope: HoldScope::Agent(f.a_lead),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(100),
        reason: Some("api hold".to_owned()),
    }];
    let change = PlaceChange::AgentMove {
        agent: f.u,
        to_team: Some(f.api_team),
    };
    let (new_rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();
    let cov = covered_by(&f.rows, &new_rows, &holds);
    assert!(cov.contains(&(f.u, f.a_lead)));
}

/// The fixture with its web team left without a lead: the lead row is gone
/// and the members sit under the CEO (0098).
fn web_without_a_lead() -> Fixture {
    let mut f = fixture();
    f.rows.retain(|row| row.agent_id != f.w_lead);
    for row in &mut f.rows {
        if row.agent_id == f.w1 || row.agent_id == f.w2 {
            row.parent_agent_id = Some(f.ceo);
        }
    }
    let web = &f.teams[0];
    f.teams[0] = Team::stored(
        web.id(),
        web.name().clone(),
        web.project_id(),
        None,
        web.created_at(),
    );
    f
}

#[test]
fn a_lead_of_a_team_without_one_takes_every_member_and_keeps_their_temps() {
    let f = web_without_a_lead();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.u,
        old_lead_stays: true,
    };

    let (rows, teams) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let row_of = |id| rows.iter().find(|row| row.agent_id == id).unwrap();
    assert_eq!(row_of(f.u).role, Some(Role::Lead));
    assert_eq!(row_of(f.u).parent_agent_id, Some(f.ceo));
    assert_eq!(row_of(f.w1).parent_agent_id, Some(f.u));
    assert_eq!(row_of(f.w2).parent_agent_id, Some(f.u));
    assert_eq!(row_of(f.t).parent_agent_id, Some(f.w1));
    assert_eq!(teams[0].lead_agent_id(), Some(f.u));
}

#[test]
fn a_move_into_a_team_without_a_lead_puts_the_agent_under_the_ceo() {
    let f = web_without_a_lead();
    let change = PlaceChange::AgentMove {
        agent: f.a1,
        to_team: Some(f.web_team),
    };

    let (rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let moved = rows.iter().find(|row| row.agent_id == f.a1).unwrap();
    assert_eq!(moved.parent_agent_id, Some(f.ceo));
    assert_eq!(moved.team_id, Some(f.web_team));
}

#[test]
fn a_hold_on_the_ceo_needs_no_kept_hold_when_a_lead_arrives_under_it() {
    let f = web_without_a_lead();
    let change = PlaceChange::LeadChange {
        team: f.web_team,
        new_lead: f.u,
        old_lead_stays: true,
    };
    let holds = [Hold {
        scope: HoldScope::Agent(f.ceo),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(1),
        reason: None,
    }];

    let (rows, _) = apply_place_change(&f.rows, &f.teams, &change, &f.temps).unwrap();

    let kept = kept_holds(&f.rows, &rows, &holds, Timestamp::from_unix_millis(2));
    assert_eq!(kept, []);
}
