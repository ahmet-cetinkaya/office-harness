// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, ScheduleId};
use schedule_domain::ChangeKind;

use super::{AgentChange, kind_words};

fn change_of<'a>(schedule_name: &'a str, kind: &'a str, fields: &'a [String]) -> AgentChange<'a> {
    AgentChange {
        agent: AgentId::generate(),
        agent_name: "The Lead",
        schedule_id: ScheduleId::generate(),
        schedule_name,
        kind,
        fields,
    }
}

fn change<'a>(kind: &'a str, fields: &'a [String]) -> AgentChange<'a> {
    change_of("nightly", kind, fields)
}

#[test]
fn the_detail_names_the_schedule_the_kind_and_the_fields() {
    let fields = ["text".to_owned(), "repeat".to_owned()];

    let edit = change("edited", &fields);

    assert_eq!(
        edit.detail(),
        format!(
            "schedule \"nightly\" ({}) edited (text, repeat)",
            edit.schedule_id
        )
    );
}

#[test]
fn the_detail_names_the_schedule_id() {
    let edit = change("made", &[]);

    assert!(edit.detail().contains(&edit.schedule_id.to_string()));
}

#[test]
fn a_name_with_a_quote_is_escaped_in_the_detail_and_the_notice() {
    let tricky = change_of("say \"hi\"\nnow", "made", &[]);

    assert!(
        tricky
            .detail()
            .starts_with("schedule \"say \\\"hi\\\"\\nnow\" (")
    );
    assert_eq!(
        tricky.notice(),
        "The Lead made schedule \"say \\\"hi\\\"\\nnow\""
    );
}

#[test]
fn a_change_with_no_fields_has_no_field_list() {
    let made = change("made", &[]);

    assert_eq!(
        made.detail(),
        format!("schedule \"nightly\" ({}) made", made.schedule_id)
    );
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
