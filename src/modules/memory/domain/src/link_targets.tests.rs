// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const HOLDER: u128 = 1;
const OWN: u128 = 2;
const OF_PROJECT: u128 = 3;
const OTHER: u128 = 4;

fn web() -> Scope {
    Scope::team("web")
}

fn shop() -> Scope {
    Scope::project("shop")
}

fn id(value: u128) -> MemoryId {
    MemoryId::from_u128(value)
}

/// The team Web of the project Shop, and a team of another project.
fn office() -> LinkTargets {
    LinkTargets::new(HashMap::from([
        (web(), shop()),
        (Scope::team("ledger"), Scope::project("bank")),
    ]))
}

fn had(entry: u128, title: &str, given_up_at: i64) -> EarlierTitle {
    EarlierTitle {
        entry_id: id(entry),
        title: title.to_owned(),
        given_up_at: Timestamp::from_unix_millis(given_up_at),
    }
}

fn target_from(targets: &LinkTargets, scope: &Scope) -> LinkTarget {
    targets.target((id(HOLDER), scope), &title_key("Port"))
}

#[test]
fn a_team_reaches_its_own_memory_before_that_of_its_project() {
    let mut targets = office();
    targets.add_title(&shop(), "PORT", id(OF_PROJECT));
    assert_eq!(
        target_from(&targets, &web()),
        LinkTarget::Entry(id(OF_PROJECT))
    );
    targets.add_title(&web(), "port", id(OWN));
    assert_eq!(target_from(&targets, &web()), LinkTarget::Entry(id(OWN)));
}

#[test]
fn no_link_leads_to_a_team_or_to_another_project() {
    let mut targets = office();
    targets.add_title(&web(), "Port", id(OWN));
    for scope in [shop(), Scope::team("app"), Scope::team("ledger")] {
        assert_eq!(target_from(&targets, &scope), LinkTarget::Missing);
    }
}

#[test]
fn a_team_that_moved_reaches_its_new_project_only() {
    let mut targets = LinkTargets::new(HashMap::from([(web(), Scope::project("bank"))]));
    targets.add_title(&shop(), "Port", id(OF_PROJECT));
    assert_eq!(target_from(&targets, &web()), LinkTarget::Missing);
    targets.add_title(&Scope::project("bank"), "Port", id(OTHER));
    assert_eq!(target_from(&targets, &web()), LinkTarget::Entry(id(OTHER)));
}

#[test]
fn a_title_of_now_in_the_project_wins_over_an_earlier_one_of_the_team() {
    let mut targets = office();
    targets.add_earlier_title(&web(), &had(OWN, "Port", 10));
    assert_eq!(target_from(&targets, &web()), LinkTarget::Entry(id(OWN)));
    targets.add_title(&shop(), "Port", id(OF_PROJECT));
    assert_eq!(
        target_from(&targets, &web()),
        LinkTarget::Entry(id(OF_PROJECT))
    );
}

#[test]
fn an_earlier_title_of_the_team_wins_over_one_of_the_project() {
    let mut targets = office();
    targets.add_earlier_title(&shop(), &had(OF_PROJECT, "Port", 20));
    assert_eq!(
        target_from(&targets, &web()),
        LinkTarget::Entry(id(OF_PROJECT))
    );
    targets.add_earlier_title(&web(), &had(OWN, "Port", 10));
    assert_eq!(target_from(&targets, &web()), LinkTarget::Entry(id(OWN)));
}

#[test]
fn among_earlier_holders_the_last_one_counts() {
    for order in [[(OWN, 10), (OTHER, 20)], [(OTHER, 20), (OWN, 10)]] {
        let mut targets = office();
        for (entry, given_up_at) in order {
            targets.add_earlier_title(&web(), &had(entry, "Port", given_up_at));
        }
        assert_eq!(target_from(&targets, &web()), LinkTarget::Entry(id(OTHER)));
    }
}

#[test]
fn a_link_to_its_own_entry_leads_nowhere() {
    let mut targets = office();
    targets.add_title(&web(), "Port", id(HOLDER));
    // The entry of the project is not taken in its place.
    targets.add_title(&shop(), "Port", id(OF_PROJECT));
    assert_eq!(target_from(&targets, &web()), LinkTarget::Itself);
}
