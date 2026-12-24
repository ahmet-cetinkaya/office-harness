// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0053 T6 at protocol level: the status of a `pi` session follows the
//! status reports that the fake `pi` writes into its terminal output, and
//! every case where the session stays estimated says why.

mod support;

use std::fs;
use std::time::{Duration, Instant};

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{FakeClis, PiScript};
use support::office_client::{Client, Office};

const QUIET_PERIOD_MS: u64 = 400;
const POLL: Duration = Duration::from_millis(25);
const LIMIT: Duration = Duration::from_secs(10);
/// The exact status shows within a second of the report (SC-003).
const REPORT_LIMIT: Duration = Duration::from_secs(1);
/// "hi" and Enter (byte 13), the line that makes the fake store its session.
const TYPED_LINE: &str = "aGkN";
const KEEPS_RUNNING: &str = "echo ready; sleep 30";
/// What a report of `working` looks like in the output of any program.
const WORKING_REPORT: &str = "printf '\\033]7501;state=working:app=pi\\033\\\\'";

const HOOK_STATUS_OFF: &str = "hook status is off";
const TURNED_OFF: &str = "the command or the login environment turns pi's status reports off";
const NO_INTERFACE: &str = "pi runs without its terminal interface, so it reports no status";
const NO_REPORT: &str = "no status report from pi arrived, so the status is estimated (on Windows the terminal layer may not pass them)";
const OLDER: &str = "pi 1.6.0 is older than 1.6.1, so it runs as a general command";

async fn open_pi(script: &PiScript) -> Office {
    open_pi_with(FakeClis::new(), script, ServerOptions::default()).await
}

async fn open_pi_with(clis: FakeClis, script: &PiScript, options: ServerOptions) -> Office {
    let office = Office::open_with_options_and_quiet_period(clis, options, QUIET_PERIOD_MS).await;
    office.clis.add_pi_cli(office.records_path(), script);
    office
}

async fn started_pi(office: &Office, client: &mut Client, additions: Option<Value>) -> String {
    let agent = client.create_agent(office, "Ana", "pi", additions).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    agent
}

async fn hook_of(client: &mut Client, agent: &str) -> Value {
    let listed = client.ask("agent.list", json!({})).await;
    listed["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|entry| entry["id"] == agent)
        .map(|entry| entry["hook"].clone())
        .expect("the agent is listed")
}

async fn wait_for_hook(client: &mut Client, agent: &str, wanted: impl Fn(&Value) -> bool) {
    let deadline = Instant::now() + LIMIT;
    loop {
        let hook = hook_of(client, agent).await;
        if wanted(&hook) {
            return;
        }
        assert!(Instant::now() < deadline, "no wanted hook state: {hook}");
        tokio::time::sleep(POLL).await;
    }
}

async fn wait_for_status_within(client: &mut Client, agent: &str, wanted: &str, limit: Duration) {
    let deadline = Instant::now() + limit;
    while client.status_of(agent).await != wanted {
        assert!(
            Instant::now() < deadline,
            "the agent did not become {wanted} within {limit:?}"
        );
        tokio::time::sleep(POLL).await;
    }
}

async fn type_line(client: &mut Client, agent: &str) {
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": TYPED_LINE}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
}

async fn wait_for_item_of_kind(client: &mut Client, kind: &str, detail: Option<&str>) {
    let deadline = Instant::now() + LIMIT;
    loop {
        let answer = client.ask("needs_you.list", json!({})).await;
        let items = answer["result"]["items"].as_array().expect("items");
        if items.iter().any(|item| {
            item["kind"] == kind && detail.is_none_or(|detail| item["detail"] == detail)
        }) {
            return;
        }
        assert!(Instant::now() < deadline, "no {kind} item: {items:?}");
        tokio::time::sleep(POLL).await;
    }
}

/// The hook state stays as it is for a while, so a change that was going to
/// come would have come.
async fn assert_estimated_with(client: &mut Client, agent: &str, reason: &str) {
    tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS + 400)).await;
    let hook = hook_of(client, agent).await;
    assert_eq!(hook["source"], "estimated", "{hook}");
    assert_eq!(hook["reason"], reason, "{hook}");
    wait_until_quiet_again(client, agent).await;
}

/// A briefing that the office types after the start makes an estimated agent
/// `working` once more. A report of `working` that counted would keep it there.
async fn wait_until_quiet_again(client: &mut Client, agent: &str) {
    client.wait_for_status(agent, "waiting_for_input").await;
}

#[tokio::test]
async fn the_first_report_makes_the_session_exact() {
    let office = open_pi(&PiScript::default().reporting_at_start(&["idle"])).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    wait_for_hook(&mut client, &agent, |hook| {
        hook["source"] == "exact" && hook["reason"].is_null()
    })
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn working_shows_within_a_second_and_done_waits_with_the_turn_stopped_item() {
    let script = PiScript::default()
        .reporting_at_start(&["idle"])
        .reporting_after_submit(&["working"]);
    let office = open_pi(&script).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    type_line(&mut client, &agent).await;

    wait_for_status_within(&mut client, &agent, "working", REPORT_LIMIT).await;
    office.serving.stop().await;

    let done = PiScript::default()
        .reporting_at_start(&["idle"])
        .reporting_after_submit(&["working", "done"]);
    let office = open_pi(&done).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;
    // The item of the startup report is not the one of the turn.
    client.dismiss_needs_you(&agent).await;
    type_line(&mut client, &agent).await;
    wait_for_item_of_kind(&mut client, "waiting_for_input", Some("turn_stopped")).await;
    assert_eq!(client.status_of(&agent).await, "waiting_for_input");
    office.serving.stop().await;
}

#[tokio::test]
async fn error_waits_with_the_turn_failed_item() {
    let script = PiScript::default()
        .reporting_at_start(&["idle"])
        .reporting_after_submit(&["working", "error"]);
    let office = open_pi(&script).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    type_line(&mut client, &agent).await;

    wait_for_item_of_kind(&mut client, "waiting_for_input", Some("turn_failed")).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn blocked_asks_permission_and_keeps_an_idle_agent_awake() {
    const MINUTE: Duration = Duration::from_millis(100);
    let script = PiScript::default()
        .reporting_at_start(&["idle"])
        .reporting_after_submit(&["working", "blocked:kind=permission"]);
    let options = ServerOptions {
        idle_sleep_tick: Duration::from_millis(50),
        idle_sleep_minute: MINUTE,
        ..ServerOptions::default()
    };
    let office = open_pi_with(FakeClis::new(), &script, options).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    type_line(&mut client, &agent).await;

    wait_for_item_of_kind(&mut client, "permission_asked", None).await;
    wait_for_hook(&mut client, &agent, |hook| hook["ask_open"] == true).await;
    client.dismiss_needs_you(&agent).await;
    client.set_setting("idle_sleep_minutes", "5").await;
    // Five idle minutes pass in half a second.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(client.status_of(&agent).await, "waiting_for_input");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_blocked_report_that_the_rate_limit_drops_changes_no_status_and_the_first_reports_still_count()
 {
    let mut states = vec!["working"; 55];
    states.push("blocked:kind=permission");
    let office = open_pi(&PiScript::default().reporting_at_start(&states)).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    // The dropped report opens the question hold (`pi_question_hold.rs`), not
    // the permission ask: nothing says that it was a blocked report.
    wait_for_hook(&mut client, &agent, |hook| hook["source"] != "estimated").await;
    // One quiet period later the stalled turn has been judged, and no ask
    // came of the dropped report.
    tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS + 400)).await;
    let hook = hook_of(&mut client, &agent).await;
    assert_eq!(hook["ask_open"], false, "{hook}");
    let items = client.ask("needs_you.list", json!({})).await;
    let asked = items["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .any(|item| item["kind"] == "permission_asked");
    assert!(!asked, "{items}");
    office.serving.stop().await;
}

#[tokio::test]
async fn hook_status_off_keeps_the_session_estimated_with_its_reason() {
    let office = open_pi(&PiScript::default().reporting_at_start(&["working"])).await;
    let mut client = office.client().await;
    client.set_setting("hook_status", "off").await;
    let agent = started_pi(&office, &mut client, None).await;

    assert_estimated_with(&mut client, &agent, HOOK_STATUS_OFF).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn status_reports_turned_off_in_the_additions_keep_the_session_estimated() {
    let office = open_pi(&PiScript::default().reporting_at_start(&["working"])).await;
    let mut client = office.client().await;
    let additions = json!({"env": [{"name": "PI_PROGRAM_STATUS", "value": "0"}]});
    let agent = started_pi(&office, &mut client, Some(additions)).await;

    assert_estimated_with(&mut client, &agent, TURNED_OFF).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn status_reports_turned_off_in_the_login_environment_are_kept_not_overridden() {
    let clis = FakeClis::new().with_login_variable("PI_PROGRAM_STATUS", "0");
    let office = open_pi_with(
        clis,
        &PiScript::default().reporting_at_start(&["working"]),
        ServerOptions::default(),
    )
    .await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    assert_estimated_with(&mut client, &agent, TURNED_OFF).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_login_value_of_one_is_kept_and_the_channel_is_on() {
    let clis = FakeClis::new().with_login_variable("PI_PROGRAM_STATUS", "1");
    let script = PiScript::default().reporting_at_start(&["idle"]);
    let office = open_pi_with(clis, &script, ServerOptions::default()).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    wait_for_hook(&mut client, &agent, |hook| hook["source"] == "exact").await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_pi_below_the_minimum_version_stays_estimated_whatever_it_prints() {
    let clis = FakeClis::new().with_cli_version("1.6.0");
    let script = PiScript::default().reporting_at_start(&["working"]);
    let office = open_pi_with(clis, &script, ServerOptions::default()).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    assert_estimated_with(&mut client, &agent, OLDER).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_command_without_the_terminal_interface_is_estimated_with_its_reason() {
    for command in ["pi -p", "pi --print", "pi --mode json", "pi --mode rpc"] {
        let office = open_pi(&PiScript::default().reporting_at_start(&["working"])).await;
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", command, None).await;
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;

        assert_estimated_with(&mut client, &agent, NO_INTERFACE).await;
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn reports_with_an_unknown_state_change_nothing() {
    let script = PiScript::default().reporting_at_start(&["clear", "bogus", "?", ""]);
    let office = open_pi(&script).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS + 400)).await;
    let hook = hook_of(&mut client, &agent).await;
    assert_eq!(hook["source"], "estimated", "{hook}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_report_printed_by_another_kind_of_session_changes_nothing() {
    let office = Office::open_with_quiet_period(FakeClis::new(), QUIET_PERIOD_MS).await;
    let mut client = office.client().await;
    for program in ["claude", "codex", "gemini", "opencode", "worker"] {
        office
            .clis
            .add(program, &format!("{WORKING_REPORT}\n{KEEPS_RUNNING}"));
        let agent = client.create_agent(&office, program, program, None).await;
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;

        tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS + 400)).await;
        let hook = hook_of(&mut client, &agent).await;
        assert_eq!(hook["source"], "estimated", "{program}: {hook}");
        wait_until_quiet_again(&mut client, &agent).await;
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn one_agents_report_changes_no_other_agent() {
    let script = PiScript::default()
        .reporting_at_start(&["idle"])
        .reporting_after_submit(&["working", "blocked:kind=permission"]);
    let office = open_pi(&script).await;
    office.clis.add("worker", KEEPS_RUNNING);
    let mut client = office.client().await;
    let other = started_pi(&office, &mut client, None).await;
    let worker = client.create_agent(&office, "Bo", "worker", None).await;
    client.start(&worker).await;
    client.wait_for_status(&worker, "waiting_for_input").await;
    let agent = client.create_agent(&office, "Cy", "pi", None).await;
    client.start(&agent).await;
    wait_for_hook(&mut client, &agent, |hook| hook["source"] == "exact").await;
    let other_before = hook_of(&mut client, &other).await;

    type_line(&mut client, &agent).await;

    wait_for_hook(&mut client, &agent, |hook| hook["ask_open"] == true).await;
    assert_eq!(hook_of(&mut client, &other).await, other_before);
    assert_eq!(hook_of(&mut client, &worker).await["source"], "estimated");
    assert_eq!(client.status_of(&other).await, "waiting_for_input");
    assert_eq!(client.status_of(&worker).await, "waiting_for_input");
    office.serving.stop().await;
}

#[tokio::test]
async fn the_server_log_and_the_agent_list_hold_no_report_text() {
    const SECRET: &str = "message-text-that-must-not-leak";
    let idle = format!("idle:msg={SECRET}:kind={SECRET}");
    let working = format!("working:msg={SECRET}");
    let script = PiScript::default()
        .reporting_at_start(&[idle.as_str()])
        .reporting_after_submit(&[working.as_str()]);
    let office = open_pi(&script).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;
    wait_for_hook(&mut client, &agent, |hook| hook["source"] == "exact").await;
    type_line(&mut client, &agent).await;
    wait_for_status_within(&mut client, &agent, "working", REPORT_LIMIT).await;

    let listed = client.ask("agent.list", json!({})).await.to_string();
    let running = office.serving.stop().await;

    assert!(!listed.contains(SECRET), "{listed}");
    assert!(
        !running.log_text().contains(SECRET),
        "the server log holds report text"
    );
}

#[tokio::test]
async fn a_pi_start_gets_the_environment_of_a_general_start_plus_the_one_value() {
    let office = Office::open_with_quiet_period(FakeClis::new(), QUIET_PERIOD_MS).await;
    let records = office.records_path().display().to_string();
    for program in ["pi", "worker"] {
        office.clis.add(
            program,
            &format!("env > {records}/env-{program}\n{KEEPS_RUNNING}"),
        );
    }
    let mut client = office.client().await;
    let additions = json!({"env": [{"name": "EXTRA_VALUE", "value": "kept"}]});
    for program in ["pi", "worker"] {
        let agent = client
            .create_agent(&office, program, program, Some(additions.clone()))
            .await;
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
    }

    let mut pi = environment_of(&records, "pi");
    let worker = environment_of(&records, "worker");
    assert!(pi.contains(&"PI_PROGRAM_STATUS=1".to_owned()), "{pi:?}");
    pi.retain(|line| line != "PI_PROGRAM_STATUS=1");
    assert_eq!(pi, worker);
    assert!(worker.contains(&"EXTRA_VALUE=kept".to_owned()));
    office.serving.stop().await;
}

/// The lines of the environment that a fake program wrote, without the
/// values that differ by agent or by shell.
fn environment_of(records: &str, program: &str) -> Vec<String> {
    let text = fs::read_to_string(format!("{records}/env-{program}")).expect("environment");
    let mut lines: Vec<String> = text
        .lines()
        .filter(|line| !line.starts_with("OFFICE_HARNESS_AGENT_TOKEN=") && !line.starts_with("_="))
        .map(str::to_owned)
        .collect();
    lines.sort();
    lines
}

fn silent_channel_options() -> ServerOptions {
    ServerOptions {
        silent_status_channel_gives_up: true,
        ..ServerOptions::default()
    }
}

#[tokio::test]
async fn a_run_with_no_report_in_one_quiet_period_takes_the_windows_reason_and_stays_estimated() {
    let script = PiScript::default().reporting_after_submit(&["working"]);
    let office = open_pi_with(FakeClis::new(), &script, silent_channel_options()).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    wait_for_hook(&mut client, &agent, |hook| hook["reason"] == NO_REPORT).await;
    // A report that comes later is ignored for this run.
    type_line(&mut client, &agent).await;
    tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS + 400)).await;
    let hook = hook_of(&mut client, &agent).await;
    assert_eq!(hook["source"], "estimated", "{hook}");
    assert_eq!(hook["reason"], NO_REPORT);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_run_that_reports_in_time_stays_exact_where_the_windows_rule_applies() {
    let script = PiScript::default().reporting_at_start(&["idle"]);
    let office = open_pi_with(FakeClis::new(), &script, silent_channel_options()).await;
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;

    tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS + 400)).await;
    let hook = hook_of(&mut client, &agent).await;
    assert_eq!(hook["source"], "exact", "{hook}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_lag_caused_by_another_agent_changes_no_status_of_a_pi_agent() {
    let office = open_pi(&PiScript::default().reporting_at_start(&["idle"])).await;
    office.clis.add(
        "worker",
        "echo ready; sleep 1; printf '\\a%.0s' $(seq 1 1200); sleep 30",
    );
    let mut client = office.client().await;
    let agent = started_pi(&office, &mut client, None).await;
    wait_for_hook(&mut client, &agent, |hook| hook["source"] == "exact").await;
    client.dismiss_needs_you(&agent).await;
    let before = hook_of(&mut client, &agent).await;
    let worker = client.create_agent(&office, "Bo", "worker", None).await;
    client.start(&worker).await;

    let deadline = Instant::now() + LIMIT;
    while !office.serving.office.log_text().contains("missed") {
        assert!(Instant::now() < deadline, "no lag happened");
        tokio::time::sleep(POLL).await;
    }

    assert_eq!(hook_of(&mut client, &agent).await, before);
    let items = client.ask("needs_you.list", json!({})).await;
    assert!(
        !items["result"]["items"]
            .to_string()
            .contains("permission_asked"),
        "{items}"
    );
    office.serving.stop().await;
}
