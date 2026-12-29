// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Keys that a person types at a question of a CLI (0094): one answer key
//! with no Enter stops holding directives and the idle sleep once its
//! question is over, and any other text still holds them. The CLIs are
//! stand-ins, and the pauses are short. Each row runs ten agents at once.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::hook_client::HookPoster;
use support::lead::{Sender, start_lead_over};
use support::office_client::{Client, Office, wait_for};

const AGENTS: usize = 10;
/// Longer than a question takes to count as gone, as the real one is: an
/// answered question else counts as one that still stands.
const QUIET_PERIOD: Duration = Duration::from_secs(2);
const TYPING_PAUSE: Duration = Duration::from_millis(300);
/// How long the screen shows no question before the question is over.
const QUESTION_GONE_AFTER: Duration = Duration::from_secs(1);
/// How soon a directive is typed once nothing holds it (SC-001).
const DELIVERY_LIMIT: Duration = Duration::from_secs(2);
/// What a busy test machine may add to that.
const MACHINE_DELAY: Duration = Duration::from_secs(5);
const IDLE_MINUTES: u32 = 5;
/// One minute of the idle setting; 5 minutes pass in half a second.
const MINUTE: Duration = Duration::from_millis(100);
const IDLE_TICK: Duration = Duration::from_millis(50);
/// The stop grace time of a sleep, which is no setting (0018/SC-002).
const STOP_GRACE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(25);
const WAIT_LIMIT: Duration = Duration::from_secs(45);

/// The HTTP status of a report that the office took.
const REPORT_TAKEN: u16 = 200;
const DIRECTIVE: &str = "hello member";
const ESCAPE: &str = "\x1b";
const UP: &str = "\x1b[A";
const ENTER: &str = "\r";
const CLEAR_LINE: &str = "\x15";
const HALF_A_LINE: &str = "half a line";
/// The wait reason of a directive that only the line of the person holds.
const UNSENT_LINE: &str = "unsent_person_text";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Session {
    Exact,
    Estimated,
}

/// A CLI that draws a choice when `ask` is written, takes the keys and draws
/// its input line anew when `end` is written, and then records its input.
fn asking_cli(folder: &Path) -> String {
    let folder = folder.display();
    format!(
        "stty raw -echo\nprintf '> '\nread -r _ < {folder}/ask\n\
         printf '\\033[2J\\033[HApply this change?\\r\\n● 1. Allow once\\r\\n  2. Reject\\r\\n'\n\
         read -r _ < {folder}/end\n\
         stty raw -echo min 0 time 1\ndd bs=64 count=1 > {folder}/answer 2> /dev/null\n\
         stty raw echo min 1 time 0\nprintf '\\033[2J\\033[H> '\ncat > {folder}/typed"
    )
}

struct Member {
    id: String,
    folder: PathBuf,
    poster: HookPoster,
}

impl Member {
    /// Lets the CLI go on; it waits at the pipe of this name.
    fn signal(&self, pipe: &str) {
        fs::write(self.folder.join(pipe), "\n").expect("signal");
    }

    async fn report(&self, cli_event: &str) {
        assert_eq!(self.poster.report(cli_event, "").await, REPORT_TAKEN);
    }

    fn got_the_directive(&self) -> bool {
        fs::read_to_string(self.folder.join("typed")).is_ok_and(|typed| typed.contains(DIRECTIVE))
    }
}

/// Ten agents of one office at the same step.
struct Row {
    session: Session,
    /// Boxed, since it is large and every step of a row carries it.
    office: Box<Office>,
    client: Client,
    members: Vec<Member>,
}

impl Row {
    async fn open(session: Session) -> Self {
        let options = ServerOptions {
            person_typing_pause: TYPING_PAUSE,
            idle_sleep_tick: IDLE_TICK,
            idle_sleep_minute: MINUTE,
            ..ServerOptions::default()
        };
        let quiet_period_ms = u64::try_from(QUIET_PERIOD.as_millis()).expect("quiet period");
        let office =
            Office::open_with_options_and_quiet_period(FakeClis::new(), options, quiet_period_ms)
                .await;
        let mut client = office.client().await;
        let mut members = Vec::new();
        for index in 0..AGENTS {
            let name = format!("asking-cli-{index}");
            let folder = office.records_path().join(&name);
            fs::create_dir(&folder).expect("folder");
            let pipes = Command::new("mkfifo")
                .args([folder.join("ask"), folder.join("end")])
                .status()
                .expect("mkfifo");
            assert!(pipes.success());
            office.clis.add(&name, &asking_cli(&folder));
            let id = client.create_agent(&office, &name, &name, None).await;
            client.start(&id).await;
            let poster = HookPoster::for_agent_in_session(&office, &id, &id);
            members.push(Member { id, folder, poster });
        }
        for member in &members {
            client
                .wait_for_status(&member.id, "waiting_for_input")
                .await;
        }
        Self {
            session,
            office: Box::new(office),
            client,
            members,
        }
    }

    async fn keys(&mut self, keys: &str) {
        for member in &self.members {
            let typed = self
                .client
                .ask(
                    "terminal.input",
                    json!({"agent_id": member.id, "data": STANDARD.encode(keys)}),
                )
                .await;
            assert_eq!(typed["ok"], true, "{typed}");
        }
    }

    /// Every agent shows its question for the quiet period, as a person reads
    /// it before the answer, and an exact one reported it.
    async fn ask(&mut self) {
        for member in &self.members {
            if self.session == Session::Exact {
                member.report("UserPromptSubmit").await;
            }
            member.signal("ask");
            if self.session == Session::Exact {
                member.report("PermissionRequest").await;
            }
        }
        self.wait_until_all("the question", |row, member| {
            row.question_stands(member) && row.has_open_question(member)
        })
        .await;
    }

    fn question_stands(&self, member: &Member) -> bool {
        let runtime = &self.office.serving.office.services.terminal.runtime;
        let agent_id = member.id.parse().expect("agent id");
        runtime.question_stands(agent_id) == Some(true)
    }

    /// Whether the question of the agent is not over, as its session tells.
    fn has_open_question(&self, member: &Member) -> bool {
        let terminal = &self.office.serving.office.services.terminal;
        let agent_id = member.id.parse().expect("agent id");
        match self.session {
            Session::Exact => terminal.hook_sessions.asked_question(agent_id).is_some(),
            Session::Estimated => terminal
                .runtime
                .screen_question(agent_id)
                .is_some_and(|it| !it.is_over),
        }
    }

    /// The question leaves every screen, with no report.
    fn clear_questions(&self) {
        for member in &self.members {
            member.signal("end");
        }
    }

    /// Every question is over. An exact session reports the end of its turn
    /// right after the screen changed, before it can pass for a stalled one.
    async fn end_questions(&self) {
        for member in &self.members {
            member.signal("end");
            if self.session == Session::Exact {
                member.report("PostToolUse").await;
                member.report("Stop").await;
            }
        }
    }

    async fn wait_until_all(&self, what: &str, is_true: impl Fn(&Self, &Member) -> bool) {
        wait_for(what, || {
            self.members
                .iter()
                .all(|member| is_true(self, member))
                .then_some(())
        })
        .await;
    }

    async fn send_directives(&self, lead: &Sender) {
        for member in &self.members {
            let sent = lead
                .send(json!({"target_agent_id": member.id, "text": DIRECTIVE}))
                .await;
            assert_eq!(sent["ok"], true, "{sent}");
        }
    }

    async fn lead(&mut self) -> Sender {
        let ids: Vec<String> = self
            .members
            .iter()
            .map(|member| member.id.clone())
            .collect();
        start_lead_over(&self.office, &mut self.client, &ids).await
    }

    fn delivered(&self) -> usize {
        self.members
            .iter()
            .filter(|member| member.got_the_directive())
            .count()
    }

    /// How many directives were typed by `deadline`; it returns early when
    /// all are.
    async fn delivered_by(&self, deadline: Instant) -> usize {
        while Instant::now() < deadline && self.delivered() < AGENTS {
            tokio::time::sleep(POLL).await;
        }
        self.delivered()
    }

    /// Why the directive of each agent waits.
    async fn wait_reasons(&mut self) -> Vec<Value> {
        let mut reasons = Vec::new();
        for member in &self.members {
            let waiting = self
                .client
                .ask("directive.waiting.list", json!({"agent_id": member.id}))
                .await;
            reasons.push(waiting["result"]["entries"][0]["reason"]["code"].clone());
        }
        reasons
    }

    /// Waits until the office names the line of the person as what holds each
    /// directive. A slow machine ends the turn and the question late, so a
    /// fixed time would measure the machine.
    async fn wait_until_only_the_line_holds(&mut self) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let reasons = self.wait_reasons().await;
            let is_question_gone = !self
                .members
                .iter()
                .any(|member| self.question_stands(member));
            if is_question_gone && reasons.iter().all(|reason| reason == UNSENT_LINE) {
                return;
            }
            assert!(Instant::now() < deadline, "{reasons:?}");
            tokio::time::sleep(POLL).await;
        }
    }

    async fn count_asleep(&mut self) -> usize {
        let listed = self.client.ask("agent.list", json!({})).await;
        let agents = listed["result"].as_array().expect("agents");
        agents
            .iter()
            .filter(|agent| agent["status"] == "asleep")
            .count()
    }

    async fn close(self) {
        let office = *self.office;
        Box::pin(office.serving.stop()).await;
    }
}

/// When everything but unsent text lets a directive in, for a question that
/// ends now. Without reports, the wait shows only after the quiet period.
fn nothing_else_holds_after(session: Session) -> Instant {
    let longest_hold = match session {
        Session::Exact => TYPING_PAUSE,
        Session::Estimated => TYPING_PAUSE.max(QUESTION_GONE_AFTER).max(QUIET_PERIOD),
    };
    Instant::now() + longest_hold
}

/// SC-001: ten of ten directives are typed with no further key.
async fn assert_answer_key_lets_directives_in(session: Session, key: &str) {
    let mut row = Row::open(session).await;
    let lead = row.lead().await;
    row.ask().await;
    row.send_directives(&lead).await;
    row.keys(key).await;
    assert_eq!(row.delivered(), 0, "the question is open");

    row.end_questions().await;

    let deadline = nothing_else_holds_after(session) + DELIVERY_LIMIT + MACHINE_DELAY;
    let delivered = row.delivered_by(deadline).await;
    assert_eq!(delivered, AGENTS, "{:?}", row.wait_reasons().await);
    row.close().await;
}

/// What a person types around the question.
#[derive(Clone, Copy, Default)]
struct Typed {
    before: Option<&'static str>,
    at_question: &'static [&'static str],
    after: Option<&'static str>,
    /// The CLI reports nothing after the keys.
    unreported_end: bool,
}

/// SC-002: no directive is typed until `release` sends or clears the line,
/// and then every one is.
async fn assert_text_holds_directives(session: Session, typed: Typed, release: &str) {
    let mut row = Row::open(session).await;
    let lead = row.lead().await;
    if let Some(line) = typed.before {
        row.keys(line).await;
    }
    row.ask().await;
    // An answer key alone lets a directive in, so one that waits could go
    // before the character after the question.
    if typed.after.is_none() {
        row.send_directives(&lead).await;
    }
    for key in typed.at_question {
        row.keys(key).await;
    }
    if typed.unreported_end {
        row.clear_questions();
    } else {
        row.end_questions().await;
    }
    if let Some(character) = typed.after {
        row.wait_until_all("the end of the question", |row, member| {
            !row.has_open_question(member)
        })
        .await;
        row.keys(character).await;
        row.send_directives(&lead).await;
    }

    row.wait_until_only_the_line_holds().await;
    tokio::time::sleep(DELIVERY_LIMIT).await;
    assert_eq!(row.delivered(), 0);
    let reasons = row.wait_reasons().await;
    assert!(
        reasons.iter().all(|reason| reason == UNSENT_LINE),
        "{reasons:?}"
    );

    row.keys(release).await;
    row.wait_until_all("the directive after the line", |_, member| {
        member.got_the_directive()
    })
    .await;
    row.close().await;
}

/// SC-003: ten of ten agents go to sleep in the time of 0018/SC-002.
async fn assert_answer_key_lets_agents_sleep(session: Session) {
    let mut row = Row::open(session).await;
    row.ask().await;
    row.client
        .set_setting("idle_sleep_minutes", &IDLE_MINUTES.to_string())
        .await;
    row.keys("1").await;
    row.end_questions().await;

    let begins_within = MINUTE * (IDLE_MINUTES + 1);
    let deadline = nothing_else_holds_after(session) + begins_within + STOP_GRACE;
    while row.count_asleep().await < AGENTS {
        let refusals: Vec<_> = row
            .members
            .iter()
            .map(|member| row.office.sleep_refusal(&member.id))
            .collect();
        assert!(Instant::now() <= deadline, "still awake: {refusals:?}");
        tokio::time::sleep(POLL).await;
    }
    row.close().await;
}

#[tokio::test]
async fn the_answer_1_lets_directives_into_an_exact_session() {
    assert_answer_key_lets_directives_in(Session::Exact, "1").await;
}

#[tokio::test]
async fn the_answer_y_lets_directives_into_an_exact_session() {
    assert_answer_key_lets_directives_in(Session::Exact, "y").await;
}

#[tokio::test]
async fn a_reported_escape_lets_directives_into_an_exact_session() {
    assert_answer_key_lets_directives_in(Session::Exact, ESCAPE).await;
}

#[tokio::test]
async fn the_answer_1_lets_directives_into_an_estimated_session() {
    assert_answer_key_lets_directives_in(Session::Estimated, "1").await;
}

#[tokio::test]
async fn the_answer_y_lets_directives_into_an_estimated_session() {
    assert_answer_key_lets_directives_in(Session::Estimated, "y").await;
}

#[tokio::test]
async fn an_escape_lets_directives_into_an_estimated_session() {
    assert_answer_key_lets_directives_in(Session::Estimated, ESCAPE).await;
}

const TWO_CHARACTERS: Typed = Typed {
    before: None,
    at_question: &["1", "2"],
    after: None,
    unreported_end: false,
};
const UP_ALONE: Typed = Typed {
    at_question: &[UP],
    ..TWO_CHARACTERS
};
const ESCAPE_THEN_UP: Typed = Typed {
    at_question: &[ESCAPE, UP],
    ..TWO_CHARACTERS
};
const LINE_THEN_ANSWER: Typed = Typed {
    before: Some(HALF_A_LINE),
    at_question: &["1"],
    ..TWO_CHARACTERS
};
const ANSWER_THEN_CHARACTER: Typed = Typed {
    at_question: &["1"],
    after: Some("x"),
    ..TWO_CHARACTERS
};
const UNREPORTED_ESCAPE: Typed = Typed {
    at_question: &[ESCAPE],
    unreported_end: true,
    ..TWO_CHARACTERS
};

#[tokio::test]
async fn two_characters_hold_directives_of_an_exact_session() {
    assert_text_holds_directives(Session::Exact, TWO_CHARACTERS, ENTER).await;
}

#[tokio::test]
async fn two_characters_hold_directives_of_an_estimated_session() {
    assert_text_holds_directives(Session::Estimated, TWO_CHARACTERS, CLEAR_LINE).await;
}

#[tokio::test]
async fn an_arrow_holds_directives_of_an_exact_session() {
    assert_text_holds_directives(Session::Exact, UP_ALONE, CLEAR_LINE).await;
}

#[tokio::test]
async fn an_arrow_holds_directives_of_an_estimated_session() {
    assert_text_holds_directives(Session::Estimated, UP_ALONE, ENTER).await;
}

#[tokio::test]
async fn an_arrow_after_escape_holds_directives_of_an_exact_session() {
    assert_text_holds_directives(Session::Exact, ESCAPE_THEN_UP, ENTER).await;
}

#[tokio::test]
async fn an_arrow_after_escape_holds_directives_of_an_estimated_session() {
    assert_text_holds_directives(Session::Estimated, ESCAPE_THEN_UP, CLEAR_LINE).await;
}

#[tokio::test]
async fn a_line_before_the_answer_holds_directives_of_an_exact_session() {
    assert_text_holds_directives(Session::Exact, LINE_THEN_ANSWER, CLEAR_LINE).await;
}

#[tokio::test]
async fn a_line_before_the_answer_holds_directives_of_an_estimated_session() {
    assert_text_holds_directives(Session::Estimated, LINE_THEN_ANSWER, ENTER).await;
}

#[tokio::test]
async fn a_character_after_the_answer_holds_directives_of_an_exact_session() {
    assert_text_holds_directives(Session::Exact, ANSWER_THEN_CHARACTER, ENTER).await;
}

#[tokio::test]
async fn a_character_after_the_answer_holds_directives_of_an_estimated_session() {
    assert_text_holds_directives(Session::Estimated, ANSWER_THEN_CHARACTER, CLEAR_LINE).await;
}

#[tokio::test]
async fn an_escape_with_no_report_holds_directives_of_an_exact_session() {
    assert_text_holds_directives(Session::Exact, UNREPORTED_ESCAPE, ENTER).await;
}

#[tokio::test]
async fn an_answer_key_lets_agents_of_an_exact_session_sleep() {
    assert_answer_key_lets_agents_sleep(Session::Exact).await;
}

#[tokio::test]
async fn an_answer_key_lets_agents_of_an_estimated_session_sleep() {
    assert_answer_key_lets_agents_sleep(Session::Estimated).await;
}
