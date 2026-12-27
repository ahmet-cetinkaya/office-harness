// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn team() -> Scope {
    Scope::team("web")
}

fn project() -> Scope {
    Scope::project("site")
}

fn agent(team: Option<Scope>, project: Option<Scope>, is_temp: bool) -> Place {
    Place::Agent {
        team,
        project,
        is_temp,
    }
}

/// 0100/SC-001: the table Access, for the team and the project.
#[test]
fn each_agent_of_the_table_reads_and_writes_as_it_says() {
    use WriteWay::{AtOnce, ForThePerson};
    let refused = None;
    let cases = [
        (
            agent(Some(team()), Some(project()), false),
            2,
            Some(AtOnce),
            Some(ForThePerson),
        ),
        (
            agent(Some(team()), Some(project()), true),
            2,
            Some(ForThePerson),
            Some(ForThePerson),
        ),
        (
            agent(None, Some(project()), false),
            1,
            refused,
            Some(ForThePerson),
        ),
        (agent(None, None, false), 0, refused, refused),
        (
            Place::Ceo {
                scopes: vec![project(), team()],
            },
            2,
            Some(ForThePerson),
            Some(ForThePerson),
        ),
    ];
    for (place, readable, team_write, project_write) in cases {
        assert_eq!(place.reach().len(), readable, "{place:?}");
        for (scope, way) in [(team(), team_write), (project(), project_write)] {
            let named = place.scope_of(&ScopeChoice::Named(scope));
            assert_eq!(
                named.ok().map(|scope| place.write_way(&scope)),
                way,
                "{place:?}"
            );
        }
    }
}

#[test]
fn a_scope_outside_the_reach_is_unknown_and_a_missing_own_one_is_named() {
    let member = agent(Some(team()), None, false);
    assert_eq!(
        member.scope_of(&ScopeChoice::Named(Scope::team("other"))),
        Err(PlaceFault::Unknown)
    );
    assert_eq!(
        member.scope_of(&ScopeChoice::Own(ScopeKind::Project)),
        Err(PlaceFault::Lacks(ScopeKind::Project))
    );
    assert_eq!(member.default_scope(), Ok(team()));
    assert_eq!(
        agent(None, Some(project()), true).default_scope(),
        Ok(project())
    );
    let ceo = Place::Ceo {
        scopes: vec![team()],
    };
    assert_eq!(ceo.default_scope(), Err(PlaceFault::NotNamed));
}
