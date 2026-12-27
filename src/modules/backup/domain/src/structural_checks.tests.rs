// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::json;

use super::*;
use crate::records::{Hold, HoldSetter, Maker, NewTemp, Schedule};
use crate::test_support::{NOW_MS, sample};
use crate::{Card, CardColumn, Link, Repeat, RepeatKind, Target, Template};

type Break = Box<dyn Fn(&mut OfficeDocument)>;

fn refused(document: &OfficeDocument) -> Refusal {
    check(document, NOW_MS).expect_err("the document is refused")
}

fn schedule(name: &str, maker: Maker) -> Schedule {
    Schedule {
        name: name.to_owned(),
        text: "Run.".to_owned(),
        target: Target::Agent(Link::Ref("a2".to_owned())),
        repeat: Repeat {
            kind: RepeatKind::Daily,
            date: None,
            time: Some("09:00".to_owned()),
            days: None,
            hours: None,
        },
        maker,
        reviewed_scope: None,
    }
}

fn agent_template_body(env: &serde_json::Value) -> serde_json::Value {
    json!({"body_version": 1, "name_pattern": "x-{n}", "command": "claude",
           "additions": {"flags": [], "env": env, "startup_prompt": null}})
}

#[test]
fn the_fixture_is_accepted() {
    check(&sample(), NOW_MS).expect("valid");
}

#[test]
fn env_value_in_a_template_body_is_refused_without_the_value() {
    let mut document = sample();
    document.templates[0].body =
        agent_template_body(&json!([{"name": "API_KEY", "value": "hunter2hunter2"}]));
    let refusal = refused(&document);
    assert_eq!(refusal.record(), "templates[0]");
    assert_eq!(refusal.field(), "body.env");
    assert!(!refusal.to_string().contains("hunter2"));
}

#[test]
fn env_value_inside_a_team_template_member_is_refused() {
    let mut document = sample();
    let member = agent_template_body(&json!([{"name": "K", "value": "v"}]));
    document.templates[1].body["members"][0]["entry"] = member;
    assert_eq!(refused(&document).record(), "templates[1]");
}

#[test]
fn null_env_values_pass() {
    let mut document = sample();
    document.templates[0].body = agent_template_body(&json!([{"name": "K", "value": null}]));
    check(&document, NOW_MS).expect("null values are the template form");
}

#[test]
fn named_placeholder_is_refused_in_any_record_without_the_name() {
    let mut document = sample();
    document.cards[1].note = "token [secret HUNTERTWO]".to_owned();
    let refusal = refused(&document);
    assert_eq!(refusal.record(), "cards[1]");
    assert_eq!(refusal.field(), "note");
    assert!(!refusal.to_string().contains("HUNTERTWO"));
}

#[test]
fn named_placeholder_inside_a_template_body_is_refused() {
    let mut document = sample();
    document.templates[0].body["additions"]["startup_prompt"] = json!("[secret ABC]");
    assert_eq!(refused(&document).record(), "templates[0]");
}

#[test]
fn nameless_and_multi_word_placeholders_pass() {
    let mut document = sample();
    document.cards[1].note = "[secret] and [secret two words]".to_owned();
    check(&document, NOW_MS).expect("not named");
}

#[test]
fn unresolved_refs_are_refused_in_every_link_field() {
    let cases: Vec<Break> = vec![
        Box::new(|d| d.agents[2].parent = Link::Ref("zz".to_owned())),
        Box::new(|d| d.agents[2].project = Some("zz".to_owned())),
        Box::new(|d| d.agents[2].team = Some("zz".to_owned())),
        Box::new(|d| d.teams[0].lead = Some("zz".to_owned())),
        Box::new(|d| d.teams[0].project = Some("zz".to_owned())),
        Box::new(|d| d.cards[0].assignee = Link::Ref("zz".to_owned())),
        Box::new(|d| d.cards[0].project = Some("zz".to_owned())),
        Box::new(|d| d.task_sessions[0].agent = Link::Ref("zz".to_owned())),
        Box::new(|d| d.schedules[0].target = Target::Agent(Link::Ref("zz".to_owned()))),
        Box::new(|d| d.schedules[0].maker = Maker::Agent(Link::Ref("zz".to_owned()))),
    ];
    for (index, break_it) in cases.iter().enumerate() {
        let mut document = sample();
        break_it(&mut document);
        assert!(check(&document, NOW_MS).is_err(), "case {index} passed");
    }
}

#[test]
fn a_null_link_is_refused_where_the_office_needs_an_agent() {
    let new_temp = |parent| {
        Target::NewTemp(NewTemp {
            parent,
            command: "claude".to_owned(),
            working_folder: None,
            own_worktree: false,
        })
    };
    let cases: Vec<Break> = vec![
        Box::new(|d| d.schedules[0].target = Target::Agent(Link::None)),
        Box::new(move |d| d.schedules[0].target = new_temp(Link::None)),
        Box::new(|d| d.schedules[0].maker = Maker::Agent(Link::None)),
        Box::new(|d| d.task_sessions[0].agent = Link::None),
    ];
    for (index, break_it) in cases.iter().enumerate() {
        let mut document = sample();
        break_it(&mut document);
        assert!(check(&document, NOW_MS).is_err(), "case {index} passed");
    }
}

#[test]
fn unresolved_ref_names_record_and_field_not_the_ref() {
    let mut document = sample();
    document.cards[0].assignee = Link::Ref("MISSINGREF".to_owned());
    let refusal = refused(&document);
    assert_eq!(
        (refusal.record(), refusal.field()),
        ("cards[0]", "assignee")
    );
    assert!(!refusal.to_string().contains("MISSINGREF"));
}

#[test]
fn a_ref_in_a_new_temp_parent_must_resolve() {
    let mut document = sample();
    document.schedules[1].target = Target::NewTemp(NewTemp {
        parent: Link::Ref("zz".to_owned()),
        command: "claude".to_owned(),
        working_folder: None,
        own_worktree: false,
    });
    assert_eq!(refused(&document).record(), "schedules[1]");
}

#[test]
fn duplicate_ref_is_refused_even_across_kinds() {
    let mut document = sample();
    document.agents[1].reference = "a1".to_owned();
    assert_eq!(refused(&document).field(), "ref");

    let mut document = sample();
    document.teams[0].reference = "p1".to_owned();
    assert_eq!(refused(&document).record(), "teams[0]");
}

#[test]
fn team_lead_that_is_not_carried_is_refused_by_the_parser() {
    let text = crate::test_support::FIXTURE
        .replace("\"lead\": \"a2\"", "\"lead\": {\"not_carried\": \"Gone\"}");
    let refusal = crate::read(text.as_bytes()).expect_err("refused");
    assert_eq!(refusal.record(), "teams[0]");
}

#[test]
fn members_must_agree_with_the_team_of_each_agent() {
    let mut document = sample();
    document.teams[0].members.pop();
    assert_eq!(refused(&document).field(), "members");

    let mut document = sample();
    document.agents[0].team = Some("t1".to_owned());
    assert_eq!(refused(&document).field(), "members");
}

#[test]
fn duplicate_names_are_refused_ignoring_case_in_each_section() {
    let mut document = sample();
    document.agents[1].name = "ADA".to_owned();
    let refusal = refused(&document);
    assert_eq!((refusal.record(), refusal.field()), ("agents[1]", "name"));
    assert!(!refusal.to_string().contains("ADA"));

    let mut document = sample();
    document.projects[1].name = "alpha".to_owned();
    assert_eq!(refused(&document).record(), "projects[1]");

    let mut document = sample();
    document.templates[1].name = "REVIEWER".to_owned();
    assert_eq!(refused(&document).record(), "templates[1]");

    let mut document = sample();
    document.schedules[1].name = "morning CHECK".to_owned();
    assert_eq!(refused(&document).record(), "schedules[1]");
}

#[test]
fn control_characters_pass_the_structural_layer_in_every_field() {
    let mut document = sample();
    document.agents[0].name = "Ada\u{1b}[31m".to_owned();
    document.agents[0].flags = vec!["--a\tb".to_owned()];
    document.cards[0].title = "line\nbreak".to_owned();
    check(&document, NOW_MS).expect("the office rules judge these fields");
}

#[test]
fn line_feed_and_tab_pass_in_prompt_text_and_notes() {
    let mut document = sample();
    document.agents[1].startup_prompt = Some("a\n\tb".to_owned());
    document.cards[0].note = "a\n\tb".to_owned();
    document.schedules[0].text = "a\nb".to_owned();
    check(&document, NOW_MS).expect("allowed");
}

#[test]
fn a_second_hold_of_one_agent_is_refused() {
    let mut document = sample();
    let hold = Hold {
        set_by: HoldSetter::Person,
        reason: None,
        since: EARLIEST_TIME_MS,
    };
    document.agents[0].holds = vec![hold.clone()];
    check(&document, NOW_MS).expect("one hold is allowed");
    document.agents[0].holds.push(hold);
    let refusal = refused(&document);
    assert_eq!((refusal.record(), refusal.field()), ("agents[0]", "holds"));
}

#[test]
fn a_hold_reason_longer_than_an_office_text_is_refused() {
    let mut document = sample();
    let hold = |reason: String| Hold {
        set_by: HoldSetter::Office,
        reason: Some(reason),
        since: EARLIEST_TIME_MS,
    };
    document.agents[0].holds = vec![hold("r".repeat(MAX_HOLD_REASON_CHARS))];
    check(&document, NOW_MS).expect("a reason at the limit is allowed");
    document.agents[0].holds = vec![hold("r".repeat(2 << 20))];

    let refusal = refused(&document);

    assert_eq!(
        (refusal.record(), refusal.field()),
        ("agents[0]", "holds.reason")
    );
}

fn many_schedules(count: usize, maker: impl Fn(usize) -> Maker) -> Vec<Schedule> {
    (0..count)
        .map(|index| schedule(&format!("s{index}"), maker(index)))
        .collect()
}

#[test]
fn schedule_cap_is_200() {
    let mut document = sample();
    document.schedules = many_schedules(200, |_| Maker::Person(true));
    check(&document, NOW_MS).expect("200 pass");
    document.schedules = many_schedules(201, |_| Maker::Person(true));
    assert_eq!(refused(&document).field(), "schedules");
}

#[test]
fn card_cap_is_200() {
    let card = |index: usize| Card {
        title: format!("c{index}"),
        note: String::new(),
        column: CardColumn::Todo,
        order: i64::try_from(index).expect("small"),
        project: None,
        assignee: Link::None,
    };
    let mut document = sample();
    document.cards = (0..200).map(card).collect();
    check(&document, NOW_MS).expect("200 pass");
    document.cards = (0..201).map(card).collect();
    assert_eq!(refused(&document).field(), "cards");
}

#[test]
fn fifty_one_schedules_of_one_agent_maker_are_refused() {
    let mut document = sample();
    let maker = |_| Maker::Agent(Link::Ref("a2".to_owned()));
    document.schedules = many_schedules(50, maker);
    check(&document, NOW_MS).expect("50 pass");
    document.schedules = many_schedules(51, maker);
    let refusal = refused(&document);
    assert_eq!(
        (refusal.record(), refusal.field()),
        ("schedules[50]", "maker")
    );
}

#[test]
fn not_carried_makers_count_toward_no_maker() {
    let mut document = sample();
    document.schedules = many_schedules(120, |_| Maker::Agent(Link::NotCarried("Gone".to_owned())));
    check(&document, NOW_MS).expect("a not_carried maker counts toward no maker");
}

#[test]
fn team_template_over_fifty_agents_is_refused() {
    let entry = agent_template_body(&json!([]));
    let team = |count: u64| json!({"body_version": 1, "lead": entry, "members": [{"entry": entry, "count": count}]});
    let mut document = sample();
    document.templates[1] = Template {
        body: team(49),
        ..document.templates[1].clone()
    };
    check(&document, NOW_MS).expect("1 lead + 49 pass");
    document.templates[1].body = team(50);
    let refusal = refused(&document);
    assert_eq!(
        (refusal.record(), refusal.field()),
        ("templates[1]", "body.members")
    );
}

fn set_time(document: &mut OfficeDocument, which: usize, time: i64) {
    match which {
        0 => document.agents[0].created_at = time,
        1 => document.agents[0].holds[0].since = time,
        2 => {
            document.agents[3]
                .archive
                .as_mut()
                .expect("archived")
                .archived_at = time;
        }
        3 => document.tasks[0].first_sent_at = time,
        4 => document.task_sessions[0].started_at = time,
        _ => document.task_sessions[0].last_used_at = time,
    }
}

#[test]
fn times_before_2000_are_refused_in_every_time_field() {
    for which in 0..6 {
        let mut document = sample();
        set_time(&mut document, which, EARLIEST_TIME_MS - 1);
        assert!(check(&document, NOW_MS).is_err(), "field {which} passed");
        set_time(&mut document, which, EARLIEST_TIME_MS);
        check(&document, NOW_MS).expect("the first millisecond of 2000 passes");
    }
}

#[test]
fn times_more_than_a_day_ahead_are_refused() {
    for which in 0..6 {
        let mut document = sample();
        set_time(&mut document, which, NOW_MS + LATEST_AHEAD_MS + 1);
        assert!(check(&document, NOW_MS).is_err(), "field {which} passed");
        set_time(&mut document, which, NOW_MS + LATEST_AHEAD_MS);
        check(&document, NOW_MS).expect("exactly 24 hours ahead passes");
    }
}

#[test]
fn person_maker_false_is_refused() {
    let mut document = sample();
    document.schedules[0].maker = Maker::Person(false);
    assert_eq!(refused(&document).field(), "maker");
}
