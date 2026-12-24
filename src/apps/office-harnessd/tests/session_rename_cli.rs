// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! How the CLI of a renamed session gets the name (0102 D5 to D7), through a
//! real server and fake CLIs: `pi` by a name command, `claude` by the answer
//! to a prompt report and at a continue, `opencode` by its title command.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{actions_named, place, running_placed};
use support::fake_cli::{CliShape, FakeClis};
use support::hook_client::HookPoster;
use support::office_client::{Client, Office, wait_for};
use support::secret_agents::{Caller, call, save};
use support::session_runs::runs_of;

const RENAME: &str = "session.rename";
const SWITCH: &str = "agents_change_structure";
const NAME: &str = "Fix the login";
/// SC-003: what a shell, a file list, or a command line would read.
const HARD_NAME: &str = r#"@src /name $HOME "now" 'x' #1"#;
const SECRET: &str = "secret-value-0102-cli";
const PROMPT: &str = "UserPromptSubmit";
const RENAME_ACTION: &str = "session_rename";
/// Ctrl+U, as `terminal.input` takes it in base64.
const CLEAR_LINE: &str = "FQ==";
/// Longer than the pause after a person's key, which a click starts too.
const SHORT_TYPING_PAUSE: Duration = Duration::from_millis(500);
/// Keeps an agent at work until the test ends.
const NEVER_ENDS: &str = "while :; do echo tick; sleep 0.1; done";
/// How long a test looks that nothing more is typed.
const NOTHING_MORE_WAIT: Duration = Duration::from_secs(3);

/// A `pi` with an input line: it draws what it gets, keeps each sent line in
/// `<records>/sent`, and stores a name as the real one does. The file
/// `<records>/blind` keeps it from drawing, and `<records>/plain` from turning
/// its paste mode on. `<records>/line` holds the line that is not sent.
fn pi_with_input_line(records: &Path) -> String {
    const SCRIPT: &str = r#"
id=''; previous=''
for argument in "$@"; do [ "$previous" = --session-id ] && id="$argument"; previous="$argument"; done
folder="$HOME/.pi/agent/sessions/--$(printf '%s' "$PWD" | sed 's|^/||; s|[/:]|-|g')--"; mkdir -p "$folder"
export records='RECORDS' file="$folder/2026-12-23T00-00-00-000Z_$id.jsonl"
printf '{"type":"session","version":3,"id":"%s","cwd":"%s"}\n' "$id" "$PWD" > "$file"
[ -e "$records/plain" ] || printf '\033[?2004h'
echo ready
stty raw -echo
cat | bash -c '
line=""
draw() { [ -e "$records/blind" ] || printf "\r\033[J> %s" "$line"; printf "%s" "$line" > "$records/line"; }
draw
while IFS= read -r -n1 key; do
  case "$key" in
    $(printf "\r"))
      printf "%s\n" "$line" >> "$records/sent"
      case "$line" in "/name "*)
        name="${line#/name }"; name="${name% }"; name="${name//\\/\\\\}"; name="${name//\"/\\\"}"
        printf "{\"type\":\"session_info\",\"name\":\"%s\"}\n" "$name" >> "$file";;
      esac
      line="";;
    "$(printf "\177")") line="${line%?}";;
    $(printf "\025")) line="";;
    $(printf "\033"))
      IFS= read -r -n2 mark
      case "$mark" in "[2") IFS= read -r -n3 mark;; esac;;
    *) line="$line$key";;
  esac
  read -r -t 0 || draw
done'
"#;
    SCRIPT.replace("RECORDS", &records.display().to_string())
}

/// A person, a lead that keeps its call credential, and one member in `pi`.
struct PiOffice {
    office: Office,
    client: Client,
    lead: Caller,
    member: String,
}

impl PiOffice {
    /// `flags` are files that shape the CLI (see `pi_with_input_line`).
    async fn open(flags: &[&str]) -> Self {
        let options = ServerOptions {
            person_typing_pause: SHORT_TYPING_PAUSE,
            ..ServerOptions::default()
        };
        let office =
            Office::open_with_options(FakeClis::new().with_cli_version("1.10.0"), options).await;
        for flag in flags {
            fs::write(office.records_path().join(flag), "").expect("flag");
        }
        let mut client = office.client().await;
        client.set_setting("hook_status", "off").await;
        let (lead_id, lead) = running_placed(
            &office,
            &mut client,
            "lead",
            (Role::Ceo, None),
            "echo ready",
        )
        .await;
        office
            .clis
            .add("pi", &pi_with_input_line(office.records_path()));
        let member = client.create_agent(&office, "member", "pi", None).await;
        place(&office, &member, Role::Lead, Some(&lead_id));
        client.start(&member).await;
        client.wait_for_status(&member, "waiting_for_input").await;
        Self {
            office,
            client,
            lead,
            member,
        }
    }

    async fn person_renames(&mut self, name: &str) -> Value {
        renamed(&mut self.client, &self.member, json!(name)).await
    }

    fn file(&self, name: &str) -> String {
        fs::read_to_string(self.office.records_path().join(name)).unwrap_or_default()
    }

    fn sent_lines(&self) -> Vec<String> {
        self.file("sent").lines().map(str::to_owned).collect()
    }

    async fn lead_directs(&self, text: &str) {
        let fields = json!({"target_agent_id": self.member, "text": text});
        let answer = call(&self.lead, "directive.send", &fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
    }

    async fn wait_for_sent(&self, line: &str) {
        wait_for(line, || {
            self.sent_lines()
                .iter()
                .any(|sent| sent == line)
                .then_some(())
        })
        .await;
    }

    async fn types(&mut self, bytes_base64: &str) {
        let fields = json!({"agent_id": self.member, "data": bytes_base64});
        let answer = self.client.ask("terminal.input", fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
    }

    /// The notifications and the Needs you items.
    async fn told_the_person(&mut self) -> [Value; 2] {
        let notes = self.client.ask("notification.list", json!({})).await;
        let items = self.client.ask("needs_you.list", json!({})).await;
        [notes["result"].clone(), items["result"].clone()]
    }

    async fn waiting_kinds(&mut self) -> Vec<Value> {
        let fields = json!({"agent_id": self.member});
        let listed = self.client.ask("directive.waiting.list", fields).await;
        listed["result"]["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .map(|entry| entry["kind"].clone())
            .collect()
    }
}

async fn renamed(client: &mut Client, agent_id: &str, name: Value) -> Value {
    let answer = client
        .ask(RENAME, json!({"agent_id": agent_id, "name": name}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

async fn current_session(client: &mut Client, agent_id: &str) -> Value {
    client.sessions(agent_id).await[0].clone()
}

async fn wait_until_in_cli(client: &mut Client, agent_id: &str) {
    for _ in 0..200 {
        if current_session(client, agent_id).await["name_in_cli"] == true {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the CLI never showed the name");
}

/// SC-002, SC-003, FR-005: the CLI gets exactly the name, and nothing else
/// about the agent changes.
#[tokio::test]
async fn an_idle_pi_gets_the_exact_name_and_no_work() {
    let mut pi = PiOffice::open(&[]).await;

    let told_before = pi.told_the_person().await;

    let result = pi.person_renames(HARD_NAME).await;

    assert_eq!(result["cli"], "shown", "{result}");
    assert_eq!(result.get("reason"), None, "{result}");
    assert_eq!(pi.sent_lines(), [format!("/name {HARD_NAME} ")]);
    let session = current_session(&mut pi.client, &pi.member).await;
    assert_eq!(session["session_name"], HARD_NAME);
    assert_eq!(session["name_in_cli"], true);
    let member = pi.member.clone();
    // The answer of this CLI to the command can count as output for a moment.
    pi.client
        .wait_for_status(&member, "waiting_for_input")
        .await;
    let agents = pi.client.ask("agent.list", json!({})).await;
    let row = agents["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["id"] == member.as_str())
        .expect("member");
    assert_eq!(row["task"], Value::Null);
    assert_eq!(pi.told_the_person().await, told_before);
    pi.office.serving.stop().await;
}

/// SC-010: a CLI with its paste mode off gets no byte.
#[tokio::test]
async fn a_pi_with_its_paste_mode_off_gets_nothing_typed() {
    let mut pi = PiOffice::open(&["plain"]).await;

    let result = pi.person_renames(NAME).await;

    assert_eq!(result["cli"], "office_only", "{result}");
    assert!(
        result["reason"]
            .as_str()
            .expect("reason")
            .contains("paste mode")
    );
    assert_eq!(pi.file("line"), "");
    assert_eq!(pi.sent_lines(), Vec::<String>::new());
    pi.office.serving.stop().await;
}

/// SC-010: a command that never shows is typed twice, never sent, and removed,
/// and the next directive arrives alone.
#[tokio::test]
async fn a_command_that_never_shows_is_removed_and_the_next_directive_arrives_alone() {
    let mut pi = PiOffice::open(&["blind"]).await;

    let _ = pi.person_renames(NAME).await;
    let member = pi.member.clone();
    for _ in 0..100 {
        if pi.waiting_kinds().await.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert_eq!(pi.waiting_kinds().await, Vec::<Value>::new());
    // The keys are written when the list is empty; the fake reads them later.
    wait_for("the removed command", || {
        pi.file("line").is_empty().then_some(())
    })
    .await;
    assert_eq!(pi.sent_lines(), Vec::<String>::new());
    let session = current_session(&mut pi.client, &member).await;
    assert_eq!(session["session_name"], NAME);
    assert_eq!(session["name_in_cli"], false);

    fs::remove_file(pi.office.records_path().join("blind")).expect("draws again");
    pi.lead_directs("please deploy").await;
    pi.wait_for_sent("please deploy").await;
    assert_eq!(pi.sent_lines(), ["please deploy"]);
    pi.office.serving.stop().await;
}

/// SC-010: a click or a deleted letter after the paste leaves the line alone,
/// and the next directive waits until the person cleared it.
#[tokio::test]
async fn a_person_who_acts_after_the_paste_keeps_the_line_and_directives_wait() {
    // A focus report, and "x" with a backspace.
    for keys in ["G1tJ", "eH8="] {
        let mut pi = PiOffice::open(&["blind"]).await;
        let member = pi.member.clone();
        let asked = pi
            .client
            .send(RENAME, json!({"agent_id": member, "name": NAME}))
            .await;
        let command = format!("/name {NAME} ");
        wait_for("the pasted command", || {
            (pi.file("line") == command).then_some(())
        })
        .await;
        pi.types(keys).await;

        let answer = pi.client.answer_of(asked).await;
        assert_eq!(answer["result"]["cli"], "office_only", "{keys}: {answer}");
        assert_eq!(pi.file("line"), command, "{keys}");
        pi.lead_directs("please deploy").await;
        tokio::time::sleep(NOTHING_MORE_WAIT).await;
        assert_eq!(pi.sent_lines(), Vec::<String>::new(), "{keys}");

        fs::remove_file(pi.office.records_path().join("blind")).expect("draws again");
        pi.types(CLEAR_LINE).await;
        pi.wait_for_sent("please deploy").await;
        assert_eq!(pi.sent_lines(), ["please deploy"], "{keys}");
        pi.office.serving.stop().await;
    }
}

/// SC-011: the switch off drops the waiting command of an agent, and both
/// records say why. Two renames leave one command.
#[tokio::test]
async fn the_switch_off_drops_a_waiting_name_command_and_records_it() {
    let mut pi = PiOffice::open(&[]).await;
    let member = pi.member.clone();
    // Unsent text of the person keeps the agent from being free.
    pi.types("YWJj").await;
    for name in ["First", NAME] {
        let fields = json!({"agent_id": member, "name": name});
        let answer = call(&pi.lead, RENAME, &fields).await;
        assert_eq!(answer["result"]["cli"], "waiting", "{answer}");
    }
    assert_eq!(pi.waiting_kinds().await, [json!("session_rename")]);

    pi.client.set_setting(SWITCH, "off").await;
    pi.types(CLEAR_LINE).await;

    for _ in 0..100 {
        if pi.waiting_kinds().await.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(pi.waiting_kinds().await, Vec::<Value>::new());
    let records = actions_named(&mut pi.client, &member, RENAME_ACTION).await;
    assert!(
        records
            .iter()
            .any(|entry| entry.to_string().contains("the person switched off")),
        "{records:?}"
    );
    assert_eq!(pi.sent_lines(), Vec::<String>::new());
    pi.office.serving.stop().await;
}

/// FR-008, SC-011: a secret saved while the command waits is not typed.
#[tokio::test]
async fn a_secret_saved_while_the_command_waits_is_not_in_the_typed_line() {
    let mut pi = PiOffice::open(&[]).await;
    let member = pi.member.clone();
    pi.types("YQ==").await;
    let result = pi.person_renames(&format!("Use {SECRET}")).await;
    assert_eq!(result["cli"], "waiting", "{result}");
    save(&mut pi.client, "TOKEN", SECRET).await;

    // The person deletes the letter, so the agent is free.
    pi.types("fw==").await;

    pi.wait_for_sent("/name Use [secret TOKEN] ").await;
    wait_until_in_cli(&mut pi.client, &member).await;
    assert!(!pi.file("sent").contains(SECRET));
    pi.office.serving.stop().await;
}

/// A `claude` of the person that started with the office settings file, and the
/// poster of its reports.
struct ClaudeOffice {
    office: Office,
    client: Client,
    agent: String,
    poster: HookPoster,
}

impl ClaudeOffice {
    async fn open() -> Self {
        let office = Office::open().await;
        office
            .clis
            .add_session_cli(CliShape::Claude, office.records_path());
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "claude", None).await;
        client.start(&agent).await;
        // Enter pressed before the CLI has set up its terminal arrives as a
        // line feed, and the session is never stored.
        client.wait_for_status(&agent, "waiting_for_input").await;
        let poster = HookPoster::for_agent(&office, &agent);
        Self {
            office,
            client,
            agent,
            poster,
        }
    }

    async fn renames(&mut self, name: Value) -> Value {
        renamed(&mut self.client, &self.agent, name).await
    }

    async fn title_of_prompt(&self) -> Value {
        let (status, body) = self.poster.answer_to(PROMPT, "").await;
        assert_eq!(status, 200);
        if body.is_empty() {
            return Value::Null;
        }
        serde_json::from_str(&body).expect("json")
    }

    fn transcript_of(&self, session: &Value) -> PathBuf {
        let id = session["cli_session_id"].as_str().expect("id");
        let home = self.office.clis.home_folder();
        home.join(format!(".claude/projects/fake-project/{id}.jsonl"))
    }

    /// Writes the title that the real CLI writes after the answer.
    async fn cli_stores_title(&mut self, title: &str) {
        let session = current_session(&mut self.client, &self.agent).await;
        let transcript = self.transcript_of(&session);
        fs::create_dir_all(transcript.parent().expect("project")).expect("project");
        let line = json!({"type": "custom-title", "customTitle": title});
        fs::write(transcript, format!("{line}\n")).expect("transcript");
    }
}

fn title_answer(name: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": PROMPT, "sessionTitle": name}})
}

/// FR-007, 0024/FR-005: only the prompt report of the main conversation gets
/// the name, a wrong secret gets the common refusal, and nothing is typed.
#[tokio::test]
async fn claude_gets_the_name_with_the_answer_to_its_next_prompt_report_only() {
    let mut claude = ClaudeOffice::open().await;
    assert_eq!(claude.title_of_prompt().await, Value::Null);

    let result = claude.renames(json!(NAME)).await;
    assert_eq!(result["cli"], "waiting", "{result}");

    let empty = (200, String::new());
    for (event, extra) in [
        (PROMPT, r#""agent_id":"helper""#),
        ("PostToolUse", ""),
        ("Stop", ""),
    ] {
        assert_eq!(
            claude.poster.answer_to(event, extra).await,
            empty,
            "{event}"
        );
    }
    let stranger = claude.poster.with_secret("wrong");
    assert_eq!(stranger.answer_to(PROMPT, "").await, (404, String::new()));

    assert_eq!(claude.title_of_prompt().await, title_answer(NAME));
    claude.cli_stores_title(NAME).await;
    let agent = claude.agent.clone();
    wait_until_in_cli(&mut claude.client, &agent).await;
    assert_eq!(claude.title_of_prompt().await, Value::Null);
    let runs = runs_of(claude.office.records_path());
    assert_eq!(runs[0].typed(), "", "nothing is typed into claude");
    claude.office.serving.stop().await;
}

/// SC-012 and D5b: a clear and a secret change the next answer, and a name
/// that the CLI never shows is answered twice.
#[tokio::test]
async fn a_name_that_waits_for_claude_follows_a_clear_and_a_secret() {
    let mut claude = ClaudeOffice::open().await;
    claude.renames(json!(NAME)).await;
    let cleared = claude.renames(Value::Null).await;
    assert_eq!(cleared["cli"], "office_only", "{cleared}");
    assert_eq!(claude.title_of_prompt().await, Value::Null);

    claude.renames(json!(format!("Use {SECRET}"))).await;
    save(&mut claude.client, "TOKEN", SECRET).await;
    let placeholder = title_answer("Use [secret TOKEN]");
    assert_eq!(claude.title_of_prompt().await, placeholder);
    assert_eq!(claude.title_of_prompt().await, placeholder);
    assert_eq!(claude.title_of_prompt().await, Value::Null);
    claude.office.serving.stop().await;
}

/// FR-007: a continue passes the name that the CLI does not show yet.
#[tokio::test]
async fn a_continue_of_claude_passes_the_name_as_a_start_option() {
    let mut claude = ClaudeOffice::open().await;
    let agent = claude.agent.clone();
    claude.renames(json!(NAME)).await;
    let session = current_session(&mut claude.client, &agent).await;
    claude.client.press_enter(&agent).await;
    let transcript = claude.transcript_of(&session);
    wait_for("the stored session", || transcript.is_file().then_some(())).await;
    claude.cli_stores_title("Another title").await;
    let stopped = claude
        .client
        .ask("agent.stop", json!({"agent_id": agent}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    claude.client.wait_for_session_end(&agent).await;

    let continued = claude
        .client
        .ask("session.continue", json!({"session_id": session["id"]}))
        .await;
    assert_eq!(continued["ok"], true, "{continued}");

    let records = claude.office.records_path().to_path_buf();
    let run = wait_for("the continued run", || runs_of(&records).into_iter().nth(1)).await;
    assert_eq!(run.argument_after("--name"), Some(NAME));
    let session = current_session(&mut claude.client, &agent).await;
    assert_eq!(session["session_name"], NAME);
    claude.cli_stores_title(NAME).await;
    wait_until_in_cli(&mut claude.client, &agent).await;
    claude.office.serving.stop().await;
}

/// FR-003: `opencode` gets the name at once, by a process of its own.
#[tokio::test]
async fn opencode_gets_the_name_through_its_title_command() {
    let office = Office::open().await;
    office
        .clis
        .add_session_cli(CliShape::Opencode, office.records_path());
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "opencode", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    client.press_enter(&agent).await;
    let stored = office.clis.xdg_folders()[1].join("opencode-sessions");
    wait_for("the stored session", || {
        fs::read_dir(&stored).ok()?.next().map(|_| ())
    })
    .await;

    let result = renamed(&mut client, &agent, json!(NAME)).await;

    assert_eq!(result["cli"], "shown", "{result}");
    assert_eq!(
        current_session(&mut client, &agent).await["name_in_cli"],
        true
    );
    office.serving.stop().await;
}

/// An agent at work keeps the command waiting; the answer comes at once.
#[tokio::test]
async fn a_general_command_and_a_stopped_agent_keep_the_name_in_the_office() {
    let office = Office::open().await;
    let mut client = office.client().await;
    office.clis.add("busy", NEVER_ENDS);
    let agent = client.create_agent(&office, "Ana", "busy", None).await;
    client.start(&agent).await;
    let running = renamed(&mut client, &agent, json!(NAME)).await;
    assert_eq!(running["cli"], "office_only", "{running}");
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_session_end(&agent).await;
    let stopped = renamed(&mut client, &agent, json!("Later")).await;
    assert_eq!(stopped["cli"], "office_only", "{stopped}");
    assert_eq!(stopped["reason"], "the agent does not run");
    office.serving.stop().await;
}
