// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use schedule_domain::ChangeKind;

use super::{AgentChange, kind_words};

fn change<'a>(kind: &'a str, fields: &'a [String]) -> AgentChange<'a> {
    AgentChange {
        agent: AgentId::generate(),
        agent_name: "The Lead",
        schedule_name: "nightly",
        kind,
        fields,
    }
}

#[test]
fn the_detail_names_the_schedule_the_kind_and_the_fields() {
    let fields = ["text".to_owned(), "repeat".to_owned()];

    assert_eq!(
        change("edited", &fields).detail(),
        "schedule \"nightly\" edited (text, repeat)"
    );
}

#[test]
fn a_change_with_no_fields_has_no_field_list() {
    assert_eq!(change("made", &[]).detail(), "schedule \"nightly\" made");
}

#[test]
fn the_notice_names_the_agent_the_schedule_and_the_change() {
    let fields = ["switched_on".to_owned()];

    assert_eq!(
        change("switched off", &fields).notice(),
        "The Lead switched off schedule \"nightly\" (switched_on)"
    );
}

#[test]
fn a_stored_kind_reads_as_words() {
    assert_eq!(kind_words(ChangeKind::SwitchedOn), "switched on");
    assert_eq!(kind_words(ChangeKind::Made), "made");
}
