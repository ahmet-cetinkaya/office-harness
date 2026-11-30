// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn each_kind_round_trips_through_its_stored_form() {
    let agent = Changer::Agent {
        name: "Lead".to_owned(),
    };
    for changer in [Changer::Person, Changer::Office, agent] {
        let stored = Changer::from_stored(changer.kind_text(), changer.name());
        assert_eq!(stored, Ok(changer));
    }
}

#[test]
fn only_an_agent_has_a_name() {
    assert_eq!(Changer::Person.name(), None);
    assert_eq!(Changer::Office.name(), None);
}

#[test]
fn an_agent_without_a_name_and_an_unknown_kind_are_refused() {
    assert!(Changer::from_stored("agent", None).is_err());
    assert!(Changer::from_stored("robot", Some("x")).is_err());
}
