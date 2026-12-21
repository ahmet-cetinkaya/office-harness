// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0053 T8: the independent test of each user story of the Pi agent kind
//! (US1 to US4), end to end through the whole server with the fake `pi`, and
//! the counts of the success criteria that a fake can give: SC-002 (ids and
//! continues), SC-004 (no office character reaches a Pi question), SC-006
//! (a task directive is the first submitted input of a new named session),
//! and SC-010 (a task name is one argument that nothing reads). The fake
//! `pi` is a shell script, so these run on Unix; Windows runs the one case
//! with a `.cmd` fake that it can (SC-010).

mod support;

#[cfg(unix)]
mod unix_scenarios {
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use agent_domain::enums::AgentStatus;
    use agent_infrastructure::persistence::{AgentRepository, SharedConnection};
    use office_harnessd::server::ServerOptions;
    use rusqlite::Connection;
    use serde_json::{Value, json};

    use crate::support::fake_cli::{FakeClis, PiQuestion, PiScript};
    use crate::support::lead::{Sender, start_lead_over};
    use crate::support::office_client::{Client, Office, wait_for};
    use crate::support::session_runs::{Run, runs_of};

    const QUIET_PERIOD_MS: u64 = 400;
    /// A quiet period that one turn of the fake cannot outlast on a loaded
    /// runner, for a test that needs each turn to end with its own report:
    /// a turn that stays quiet for a whole quiet period turns late (0024).
    const TURN_SAFE_QUIET_PERIOD_MS: u64 = 3_000;
    const POLL: Duration = Duration::from_millis(25);
    /// Every test holds this while it runs. The test that times the status
    /// against the report (SC-003, one second) takes it alone, so a busy
    /// runner that is also running the other twelve agents cannot starve the
    /// server for longer than that budget.
    static MACHINE: tokio::sync::RwLock<()> = tokio::sync::RwLock::const_new(());

    async fn share_the_machine() -> tokio::sync::RwLockReadGuard<'static, ()> {
        MACHINE.read().await
    }

    async fn run_alone() -> tokio::sync::RwLockWriteGuard<'static, ()> {
        MACHINE.write().await
    }
    const LIMIT: Duration = Duration::from_secs(10);
    /// How long the office may take to type into a run, as long as
    /// `wait_for` allows.
    const TYPED_LIMIT: Duration = Duration::from_secs(60);
    /// The exact status shows within a second of the report (SC-003).
    const REPORT_LIMIT: Duration = Duration::from_secs(1);
    /// How long a test watches a terminal to see that nothing more arrives.
    const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
    /// The question appears this long after the first output: well inside
    /// the quiet period, so a late runner still draws it before the office
    /// could type a startup prompt.
    const QUESTION_DELAY_MS: u32 = 50;
    /// The question of a scenario without a startup prompt, drawn after the
    /// screen of the start has settled.
    const SETTLED_QUESTION_DELAY_MS: u32 = 300;
    /// What the start of an agent and the first output may take on a slow
    /// runner, before the question can show.
    const START_SLACK: Duration = Duration::from_secs(2);
    /// "hi" and Enter (byte 13), the line that makes the fake store its
    /// session.
    const TYPED_LINE: &str = "aGkN";
    /// A person's digit, as the terminal gets it.
    const DIGIT_ONE: &str = "MQ==";
    const STARTUP_PROMPT: &str = "review me";
    const TASK_TEXT: &str = "fix the login form";
    const FOLLOW_UP_TEXT: &str = "also check the logout";
    const PASTE_START: &str = "\u{1b}[200~";
    const PASTE_END: &str = "\u{1b}[201~";
    const IDLE_MINUTES: &str = "5";
    /// One minute of the idle sleep setting, so five idle minutes pass in
    /// half a second.
    const MINUTE: Duration = Duration::from_millis(100);
    const OLDER: &str = "pi 1.6.0 is older than 1.6.1, so it runs as a general command";
    const HOOK_STATUS_OFF: &str = "hook status is off";
    /// SC-002: ten sessions, then the paths that continue them.
    const SESSION_COUNT: usize = 10;
    const PICKS: usize = 5;
    const BULK_RESUMES: usize = 3;
    /// SC-004: how many agents, directives, and false reports each case has.
    const QUESTION_COUNT: usize = 10;
    const DIRECTIVES_PER_AGENT: usize = 5;
    const FALSE_REPORTS: u32 = 4;
    /// SC-006: the number of task directives.
    const TASK_COUNT: usize = 10;
    /// SC-010: the number of hostile task names.
    const HOSTILE_NAME_COUNT: usize = 20;
    /// The file that a command run from a hostile task name would create.
    const CANARY: &str = "ran";
    /// The arguments of a named start: `--session-id <id> --name <name>`.
    const NAMED_START_ARGUMENTS: usize = 4;
    /// The file whose creation closes the fake's question.
    const ANSWERED_SIGNAL: &str = "answered";
    /// A program that prints a line and then idles, so it may sleep.
    const IDLE_PROGRAM: &str = "idle-cli";

    // ----- helpers shared by the scenarios -----

    /// The files of `folder` and of every folder below it.
    fn files_under(folder: &Path) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                found.extend(files_under(&path));
            } else {
                found.push(path);
            }
        }
        found
    }

    fn short_typing_pause() -> ServerOptions {
        ServerOptions {
            person_typing_pause: Duration::from_secs(1),
            ..ServerOptions::default()
        }
    }

    fn sleeping_options() -> ServerOptions {
        ServerOptions {
            idle_sleep_tick: Duration::from_millis(50),
            idle_sleep_minute: MINUTE,
            ..short_typing_pause()
        }
    }

    async fn open_office(clis: FakeClis, options: ServerOptions, script: &PiScript) -> Office {
        open_office_with_quiet_period(clis, options, script, QUIET_PERIOD_MS).await
    }

    async fn open_office_with_quiet_period(
        clis: FakeClis,
        options: ServerOptions,
        script: &PiScript,
        quiet_period_ms: u64,
    ) -> Office {
        let office =
            Office::open_with_options_and_quiet_period(clis, options, quiet_period_ms).await;
        office.clis.add_pi_cli(office.records_path(), script);
        office
    }

    /// What a Pi member's terminal gets when the office submits `text`.
    fn submitted(text: &str) -> String {
        format!("{PASTE_START}{text}{PASTE_END}\r")
    }

    /// Everything the fake `pi` starts received on their terminals.
    fn typed_text(office: &Office) -> String {
        runs_of(office.records_path())
            .iter()
            .map(Run::typed)
            .collect()
    }

    async fn assert_nothing_typed_for(office: &Office, wait: Duration) {
        tokio::time::sleep(wait).await;
        assert_eq!(
            typed_text(office),
            "",
            "the office typed into a Pi question"
        );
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

    /// How many times the fake `pi` reported `state` at a turn, in all its
    /// starts.
    fn turn_reports_of(office: &Office, state: &str) -> usize {
        runs_of(office.records_path())
            .iter()
            .map(|run| run.reported().lines().filter(|line| *line == state).count())
            .sum()
    }

    /// Waits until the fake `pi` reported `state` for the `count`th time,
    /// and returns an instant that comes before that report: the last check
    /// that did not see it, or `typed` (when the turn was typed) if the
    /// first check saw it. A limit timed from it covers the whole way from
    /// the report to the status, and not the time the fake takes to see the
    /// typed line on a loaded runner.
    async fn wait_for_turn_report(
        office: &Office,
        state: &str,
        count: usize,
        typed: Instant,
    ) -> Instant {
        let deadline = Instant::now() + LIMIT;
        let mut before_the_report = typed;
        loop {
            let checked = Instant::now();
            if turn_reports_of(office, state) >= count {
                return before_the_report;
            }
            assert!(
                checked < deadline,
                "the fake did not report {state} {count} times"
            );
            before_the_report = checked;
            tokio::time::sleep(POLL).await;
        }
    }

    async fn wait_for_status_within(
        client: &mut Client,
        agent: &str,
        wanted: &str,
        limit: Duration,
        reported: Instant,
    ) {
        let deadline = reported + limit;
        while client.status_of(agent).await != wanted {
            assert!(
                Instant::now() < deadline,
                "the agent did not become {wanted} within {limit:?} of the report"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    async fn type_in(client: &mut Client, agent: &str, data: &str) {
        let typed = client
            .ask("terminal.input", json!({"agent_id": agent, "data": data}))
            .await;
        assert_eq!(typed["ok"], true, "{typed}");
    }

    async fn items_of(client: &mut Client, agent: &str) -> Vec<Value> {
        let answer = client.ask("needs_you.list", json!({})).await;
        answer["result"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .filter(|item| item["agent_id"] == agent)
            .cloned()
            .collect()
    }

    async fn wait_for_item(client: &mut Client, agent: &str, kind: &str, detail: Option<&str>) {
        let deadline = Instant::now() + LIMIT;
        loop {
            let items = items_of(client, agent).await;
            if items.iter().any(|item| {
                item["kind"] == kind && detail.is_none_or(|detail| item["detail"] == detail)
            }) {
                return;
            }
            assert!(Instant::now() < deadline, "no {kind} item: {items:?}");
            tokio::time::sleep(POLL).await;
        }
    }

    /// Dismisses every Needs you item of the agent, so the next item that
    /// shows is the one of the next step.
    async fn clear_items(client: &mut Client, agent: &str) {
        let deadline = Instant::now() + LIMIT;
        while !items_of(client, agent).await.is_empty() {
            assert!(Instant::now() < deadline, "the items of {agent} stay");
            let dismissed = client
                .ask("needs_you.dismiss", json!({"agent_id": agent}))
                .await;
            assert_eq!(dismissed["ok"], true, "{dismissed}");
        }
    }

    fn mark(office: &Office, agent: &str, status: AgentStatus) {
        let connection =
            Connection::open(office.serving.office.config.database_path()).expect("database");
        AgentRepository::new(SharedConnection::new(connection))
            .update_status(agent.parse().expect("agent id"), status)
            .expect("status");
    }

    /// The name that the fake `pi` stored for the session `cli_session_id`,
    /// as its `/resume` list would show it.
    fn stored_name_of(office: &Office, cli_session_id: &str) -> Option<String> {
        let suffix = format!("_{cli_session_id}.jsonl");
        let file = files_under(&office.clis.home_folder().join(".pi"))
            .into_iter()
            .find(|path| path.to_string_lossy().ends_with(&suffix))?;
        fs::read_to_string(file)
            .ok()?
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|line| line["type"] == "session_info")
            .and_then(|line| line["name"].as_str().map(str::to_owned))
    }

    /// The arguments of a plain start: the session id of the office, and
    /// nothing else.
    fn assert_only_the_session_id(run: &Run, cli_session_id: &str) {
        assert_eq!(
            run.arguments,
            ["--session-id", cli_session_id],
            "the start holds another option"
        );
    }

    // ----- one agent, no lead (US1, US2, SC-002) -----

    /// A `pi` agent that ran once, took a line so that the fake stored its
    /// session, and was stopped. Returns the agent and the session's id.
    async fn agent_with_stored_session(
        client: &mut Client,
        office: &Office,
        name: &str,
    ) -> (String, String) {
        let agent = client.create_agent(office, name, "pi", None).await;
        let before = runs_of(office.records_path()).len();
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        type_in(client, &agent, TYPED_LINE).await;
        let id = wait_for("the stored session id", || {
            runs_of(office.records_path())
                .get(before)
                .and_then(|run| run.cli_session_id.clone())
        })
        .await;
        let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
        assert_eq!(stopped["ok"], true, "{stopped}");
        (agent, id)
    }

    async fn wait_for_starts(office: &Office, count: usize) {
        wait_for("the starts", || {
            (runs_of(office.records_path()).len() >= count).then_some(())
        })
        .await;
    }

    async fn latest_session_of(client: &mut Client, agent: &str) -> String {
        let sessions = client.sessions(agent).await;
        sessions[0]["id"].as_str().expect("session id").to_owned()
    }

    /// US1, independent test: create an agent with the command `pi`, prompt
    /// it, stop it, and continue its session from the session list. The
    /// fake cannot show a history, so the proof is the start: the recorded
    /// id, in the working folder, by no name and no "latest".
    #[tokio::test]
    async fn us1_a_pi_session_starts_with_a_recorded_id_and_a_pick_continues_that_id() {
        let _shared = share_the_machine().await;
        let office = open_office(
            FakeClis::new(),
            ServerOptions::default(),
            &PiScript::default(),
        )
        .await;
        let mut client = office.client().await;

        let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;

        let first = &runs_of(office.records_path())[0];
        assert_only_the_session_id(first, &id);
        let sessions = client.sessions(&agent).await;
        assert_eq!(sessions.len(), 1, "{sessions:?}");
        assert_eq!(sessions[0]["cli_session_id"], id.as_str(), "{sessions:?}");
        let session = latest_session_of(&mut client, &agent).await;
        let answer = client
            .ask("session.continue", json!({"session_id": session}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        wait_for_starts(&office, 2).await;
        assert_only_the_session_id(&runs_of(office.records_path())[1], &id);

        // Scenario 4: Pi no longer holds the session, so a pick starts nothing.
        let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
        assert_eq!(stopped["ok"], true, "{stopped}");
        office.clis.delete_session(&id);
        let refused = client
            .ask("session.continue", json!({"session_id": session}))
            .await;
        assert_eq!(refused["ok"], false, "{refused}");
        let message = refused["error"]["message"].as_str().expect("message");
        assert!(message.starts_with("cannot be continued: "), "{message}");
        tokio::time::sleep(NOTHING_MORE_WAIT).await;
        assert_eq!(runs_of(office.records_path()).len(), 2);
        office.serving.stop().await;
    }

    /// US1 scenario 5: a Pi below the minimum version runs as a general
    /// command.
    #[tokio::test]
    async fn us1_a_pi_older_than_1_6_1_runs_as_a_general_command_and_says_why() {
        let _shared = share_the_machine().await;
        let office = open_office(
            FakeClis::new().with_cli_version("1.6.0"),
            ServerOptions::default(),
            &PiScript::default(),
        )
        .await;
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "pi", None).await;

        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;

        let runs = runs_of(office.records_path());
        assert_eq!(runs[0].argument_after("--session-id"), None);
        assert!(
            runs[0].arguments.iter().all(String::is_empty),
            "the start holds an argument: {:?}",
            runs[0].arguments
        );
        wait_for_hook(&mut client, &agent, |hook| hook["reason"] == OLDER).await;
        office.serving.stop().await;
    }

    /// SC-002 with the fake: 10 new sessions have 10 different ids, 10 of 10
    /// continues (5 picks, 3 bulk resumes, 2 wakes) start on their own
    /// session's id, and 0 starts are by name or by latest session.
    #[tokio::test]
    async fn sc002_ten_sessions_have_ten_ids_and_ten_continues_use_their_own_id() {
        let _shared = share_the_machine().await;
        let office = open_office(
            FakeClis::new(),
            ServerOptions {
                resume_check_period: Duration::from_secs(2),
                ..ServerOptions::default()
            },
            &PiScript::default(),
        )
        .await;
        let mut client = office.client().await;
        let mut sessions = Vec::new();
        for number in 0..SESSION_COUNT {
            sessions.push(
                agent_with_stored_session(&mut client, &office, &format!("Agent {number}")).await,
            );
        }
        let mut ids: Vec<&str> = sessions.iter().map(|(_, id)| id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SESSION_COUNT, "the ids repeat: {ids:?}");

        for (number, (agent, id)) in sessions.iter().enumerate() {
            let before = runs_of(office.records_path()).len();
            let request = if number < PICKS {
                let session = latest_session_of(&mut client, agent).await;
                client
                    .send("session.continue", json!({"session_id": session}))
                    .await
            } else if number < PICKS + BULK_RESUMES {
                mark(&office, agent, AgentStatus::Interrupted);
                client
                    .send("resume.start", json!({"agent_ids": [agent]}))
                    .await
            } else {
                mark(&office, agent, AgentStatus::Asleep);
                client.send("wake.start", json!({"agent_id": agent})).await
            };
            let answer = client.answer_of(request).await;
            assert_eq!(answer["ok"], true, "{answer}");
            wait_for_starts(&office, before + 1).await;
            let run = &runs_of(office.records_path())[before];
            assert_only_the_session_id(run, id);
        }
        office.serving.stop().await;
    }

    fn trust_script(signal: &Path, delay_ms: u32) -> PiScript {
        PiScript::default()
            .asking_after_ms(delay_ms)
            .closing_the_question_when(signal)
    }

    /// US2, independent test: send 3 prompts and cause 1 project trust
    /// question, and watch the status, its source, and the item. (The fake
    /// reports a run as working, then done, for each prompt.)
    #[tokio::test]
    async fn us2_pi_reports_working_and_done_for_three_prompts_and_blocked_for_one_question() {
        let _alone = run_alone().await;
        let signal_folder = tempfile::tempdir().expect("signal folder");
        let signal = signal_folder.path().join(ANSWERED_SIGNAL);
        let script = trust_script(&signal, SETTLED_QUESTION_DELAY_MS)
            .reporting_every_turn(&["working", "done"]);
        let office = open_office_with_quiet_period(
            FakeClis::new(),
            ServerOptions::default(),
            &script,
            TURN_SAFE_QUIET_PERIOD_MS,
        )
        .await;
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "pi", None).await;
        client.start(&agent).await;

        // Scenario 3: the trust question is an ask, and the status waits.
        wait_for_hook(&mut client, &agent, |hook| hook["ask_open"] == true).await;
        assert_eq!(client.status_of(&agent).await, "waiting_for_input");
        wait_for_item(&mut client, &agent, "permission_asked", None).await;
        assert_eq!(hook_of(&mut client, &agent).await["source"], "exact");

        // The person answers, and the question closes.
        type_in(&mut client, &agent, DIGIT_ONE).await;
        fs::write(&signal, b"").expect("signal");
        wait_for_hook(&mut client, &agent, |hook| hook["ask_open"] == false).await;
        for prompt in 1..=3 {
            clear_items(&mut client, &agent).await;
            let typed = Instant::now();
            type_in(&mut client, &agent, TYPED_LINE).await;
            let reported = wait_for_turn_report(&office, "working", prompt, typed).await;
            wait_for_status_within(&mut client, &agent, "working", REPORT_LIMIT, reported).await;
            let hook = hook_of(&mut client, &agent).await;
            assert_eq!(hook["source"], "exact", "prompt {prompt}: {hook}");
            wait_for_item(
                &mut client,
                &agent,
                "waiting_for_input",
                Some("turn_stopped"),
            )
            .await;
            assert_eq!(client.status_of(&agent).await, "waiting_for_input");
        }
        office.serving.stop().await;
    }

    /// US2 scenario 4: the hook status is off, so the session is estimated
    /// and the details say why.
    #[tokio::test]
    async fn us2_with_the_hook_status_off_the_session_is_estimated_and_says_why() {
        let _shared = share_the_machine().await;
        let script = PiScript::default().reporting_at_start(&["working"]);
        let office = open_office(FakeClis::new(), ServerOptions::default(), &script).await;
        let mut client = office.client().await;
        client.set_setting("hook_status", "off").await;
        let agent = client.create_agent(&office, "Ana", "pi", None).await;

        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;

        tokio::time::sleep(Duration::from_millis(QUIET_PERIOD_MS) + NOTHING_MORE_WAIT).await;
        let hook = hook_of(&mut client, &agent).await;
        assert_eq!(hook["source"], "estimated", "{hook}");
        assert_eq!(hook["reason"], HOOK_STATUS_OFF, "{hook}");
        office.serving.stop().await;
    }

    // ----- a lead over members (US3, US4, SC-004, SC-006, SC-010) -----

    /// A lead over one `pi` member, which is started and waits for input.
    struct Team {
        office: Office,
        client: Client,
        member: String,
        sender: Sender,
    }

    impl Team {
        async fn open(script: &PiScript, additions: Option<Value>) -> Self {
            Self::open_prepared(script, additions, |_| {}).await
        }

        /// As `open`, after `prepare` set the office up before the member
        /// starts.
        async fn open_prepared(
            script: &PiScript,
            additions: Option<Value>,
            prepare: impl FnOnce(&Office),
        ) -> Self {
            let office = open_office(FakeClis::new(), short_typing_pause(), script).await;
            prepare(&office);
            let mut client = office.client().await;
            let member = client
                .create_agent(&office, "Member", "pi", additions)
                .await;
            let sender = start_lead_over(&office, &mut client, std::slice::from_ref(&member)).await;
            client.start(&member).await;
            client.wait_for_status(&member, "waiting_for_input").await;
            Self {
                office,
                client,
                member,
                sender,
            }
        }

        fn runs(&self) -> Vec<Run> {
            runs_of(self.office.records_path())
        }

        async fn send(&self, text: &str, task: Value) -> Value {
            let mut request = json!({"target_agent_id": self.member, "text": text});
            for (key, value) in task.as_object().expect("task fields") {
                request[key] = value.clone();
            }
            self.sender.send(request).await
        }

        /// Waits until the terminal of start `index` has received `typed`.
        async fn wait_for_typed(&mut self, index: usize, typed: &str) -> Vec<Run> {
            let deadline = Instant::now() + TYPED_LIMIT;
            loop {
                let runs = self.runs();
                let seen = runs.get(index).map(Run::typed);
                if seen == Some(typed) {
                    return runs;
                }
                if Instant::now() >= deadline {
                    let member = self.member_entry().await;
                    panic!(
                        "run {index} of {} got {seen:?}, not {typed:?}; the member is {member}",
                        runs.len()
                    );
                }
                tokio::time::sleep(POLL).await;
            }
        }

        /// The member's line in the agent list: its status and hook state.
        async fn member_entry(&mut self) -> Value {
            let listed = self.client.ask("agent.list", json!({})).await;
            listed["result"]
                .as_array()
                .and_then(|agents| agents.iter().find(|entry| entry["id"] == self.member))
                .cloned()
                .unwrap_or(listed)
        }

        /// A person types a line into the member, so its run had input.
        async fn person_types(&mut self) {
            let last = self.runs().len() - 1;
            type_in(&mut self.client, &self.member, TYPED_LINE).await;
            wait_for("the person's line", || {
                self.runs()
                    .get(last)
                    .and_then(|run| run.cli_session_id.clone())
            })
            .await;
        }

        /// The task session line of `task_id` in the member's session list.
        async fn session_line_of(&mut self, task_id: &str) -> Value {
            let sessions = self.client.sessions(&self.member).await;
            sessions
                .into_iter()
                .find(|session| session["task_id"] == task_id)
                .expect("the line of the task")
        }

        async fn wait_for_name_in_cli(&mut self, task_id: &str) {
            let deadline = Instant::now() + LIMIT;
            while self.session_line_of(task_id).await["name_in_cli"] != true {
                assert!(
                    Instant::now() < deadline,
                    "{task_id} never counted as named in the CLI"
                );
                tokio::time::sleep(POLL).await;
            }
        }

        /// Sends a new task, waits until its run took the text as its first
        /// submitted input, and returns the run's index and session id.
        async fn run_task(&mut self, text: &str, task_name: &str) -> (usize, String, String) {
            self.run_task_typing(text, task_name, &submitted(text))
                .await
        }

        /// As `run_task`, for a member whose first input also holds its
        /// startup prompt.
        async fn run_task_typing(
            &mut self,
            text: &str,
            task_name: &str,
            typed: &str,
        ) -> (usize, String, String) {
            let index = self.runs().len();
            let answer = self.send(text, json!({"task_name": task_name})).await;
            assert_eq!(answer["ok"], true, "{answer}");
            let task_id = answer["result"]["task_id"]
                .as_str()
                .expect("task id")
                .to_owned();
            self.wait_for_typed(index, typed).await;
            let id = wait_for("the stored session id", || {
                self.runs()
                    .get(index)
                    .and_then(|run| run.cli_session_id.clone())
            })
            .await;
            (index, id, task_id)
        }
    }

    fn trust_prompt_script(signal: &Path, environment: &Path) -> PiScript {
        trust_script(signal, QUESTION_DELAY_MS).recording_its_environment_in(environment)
    }

    /// US3, independent test: in a folder with `.pi/settings.json`, start
    /// the agent. The trust question shows, and 0 office characters are
    /// typed until the person answers it.
    #[tokio::test]
    async fn us3_a_trust_question_holds_every_office_character_until_the_person_answers() {
        let _shared = share_the_machine().await;
        let signal_folder = tempfile::tempdir().expect("signal folder");
        let signal = signal_folder.path().join(ANSWERED_SIGNAL);
        let environment = tempfile::tempdir().expect("environment folder");
        let script = trust_prompt_script(&signal, environment.path());
        let mut team = Team::open_prepared(
            &script,
            Some(json!({"startup_prompt": STARTUP_PROMPT})),
            |office| {
                let project = Path::new(office.work_path()).join(".pi");
                fs::create_dir_all(&project).expect("project folder");
                fs::write(project.join("settings.json"), "{}").expect("project settings");
            },
        )
        .await;
        let member = team.member.clone();

        // Scenario 1: the question shows as an ask, and nothing is typed.
        wait_for_hook(&mut team.client, &member, |hook| hook["ask_open"] == true).await;
        assert_eq!(team.client.status_of(&member).await, "waiting_for_input");
        wait_for_item(&mut team.client, &member, "permission_asked", None).await;
        assert_nothing_typed_for(&team.office, NOTHING_MORE_WAIT).await;

        // Scenario 3: a directive waits in its queue.
        let answer = team.send("directive-000", json!({})).await;
        assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
        assert_nothing_typed_for(&team.office, NOTHING_MORE_WAIT).await;

        // Scenario 4: no option or value trusts the project or answers.
        let recorded = team.client.sessions(&member).await[0]["cli_session_id"]
            .as_str()
            .expect("a recorded id")
            .to_owned();
        assert_only_the_session_id(&team.runs()[0], &recorded);
        assert_environment_trusts_nothing(environment.path());

        // Scenario 2: the person answered, so the prompt is typed, unsent.
        type_in(&mut team.client, &member, DIGIT_ONE).await;
        fs::write(&signal, b"").expect("signal");
        wait_for("the startup prompt", || {
            typed_text(&team.office)
                .contains(STARTUP_PROMPT)
                .then_some(())
        })
        .await;
        tokio::time::sleep(NOTHING_MORE_WAIT).await;
        let typed = typed_text(&team.office);
        assert!(!typed.contains('\r'), "the prompt was submitted: {typed:?}");
        Box::pin(team.office.serving.stop()).await;
    }

    /// The only Pi variable that the office sets is the one that turns on
    /// the status reports, and nothing in the environment names trust.
    fn assert_environment_trusts_nothing(folder: &Path) {
        let files = files_under(folder);
        assert_eq!(files.len(), 1, "{files:?}");
        let text = fs::read_to_string(&files[0]).expect("environment");
        let pi_lines: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("PI_"))
            .collect();
        assert_eq!(pi_lines, ["PI_PROGRAM_STATUS=1"], "{text}");
        assert!(
            !text.to_lowercase().contains("trust"),
            "a variable names trust: {text}"
        );
    }

    /// US4, independent test: a lead sends the task directive "fix login"
    /// to a Pi member. The new run holds a new id and the session name, and
    /// the startup prompt followed by the task text is its first submitted
    /// input.
    #[tokio::test]
    async fn us4_a_task_directive_opens_a_named_pi_session_and_a_later_one_reopens_it_by_id() {
        let _shared = share_the_machine().await;
        let mut team = Team::open(
            &PiScript::default(),
            Some(json!({"startup_prompt": STARTUP_PROMPT})),
        )
        .await;
        team.person_types().await;
        let earlier_id = team.runs()[0].cli_session_id.clone().expect("an id");

        // Scenario 1: a new run, a new id, the name as a start option.
        let answer = team
            .send(TASK_TEXT, json!({"task_name": "fix login"}))
            .await;
        assert_eq!(answer["result"]["task_id"], "T-1", "{answer}");
        let typed = submitted(&format!("{STARTUP_PROMPT}\n\n{TASK_TEXT}"));
        let runs = team.wait_for_typed(1, &typed).await;
        let first_task_id = wait_for("the task's session id", || {
            team.runs()
                .get(1)
                .and_then(|run| run.cli_session_id.clone())
        })
        .await;
        assert_ne!(first_task_id, earlier_id);
        assert_eq!(runs[1].argument_after("--name"), Some("fix login T-1"));
        assert_eq!(
            runs[1].argument_after("--session-id"),
            Some(first_task_id.as_str())
        );
        assert_eq!(
            stored_name_of(&team.office, &first_task_id).as_deref(),
            Some("fix login T-1")
        );
        team.wait_for_name_in_cli("T-1").await;

        // Scenario 3: a name that starts with `-` or `/` is one argument.
        for (number, name) in ["-x", "/quit"].into_iter().enumerate() {
            let (index, id, _) = team.run_task_typing(TASK_TEXT, name, &typed).await;
            let session_name = format!("{name} T-{}", number + 2);
            let run = &team.runs()[index];
            assert_eq!(
                run.arguments.len(),
                NAMED_START_ARGUMENTS,
                "{:?}",
                run.arguments
            );
            assert_eq!(run.argument_after("--name"), Some(session_name.as_str()));
            assert_eq!(
                stored_name_of(&team.office, &id).as_deref(),
                Some(session_name.as_str())
            );
        }

        // Scenario 2: a directive with id T-1 goes to the session of T-1.
        let index = team.runs().len();
        team.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;
        let runs = team.wait_for_typed(index, &submitted(FOLLOW_UP_TEXT)).await;
        assert_only_the_session_id(&runs[index], &first_task_id);
        Box::pin(team.office.serving.stop()).await;
    }

    /// SC-006 with the fake: 10 task directives to a member whose command
    /// holds no message (the first one to a freshly started member), each
    /// the first submitted input of a new session, each name in the store.
    #[tokio::test]
    async fn sc006_ten_task_directives_are_first_inputs_of_new_sessions_with_their_names() {
        let _shared = share_the_machine().await;
        let mut team = Team::open(&PiScript::default(), None).await;
        let mut ids = Vec::new();
        for number in 1..=TASK_COUNT {
            let (index, id, task_id) = team.run_task(TASK_TEXT, &format!("task {number}")).await;
            let run = &team.runs()[index];
            assert_eq!(run.typed(), submitted(TASK_TEXT), "task {number}");
            assert_eq!(run.typed().matches('\r').count(), 1, "task {number}");
            assert_eq!(
                stored_name_of(&team.office, &id),
                Some(format!("task {number} {task_id}")),
                "task {number}"
            );
            team.wait_for_name_in_cli(&task_id).await;
            ids.push(id);
        }
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), TASK_COUNT, "a session repeats: {ids:?}");
        Box::pin(team.office.serving.stop()).await;
    }

    /// The 20 task names of SC-010: each holds a character that a shell, a
    /// command host, or an option parser reads. `{canary}` becomes a path
    /// that a command run from the name would create. A relative canary
    /// keeps every name under the 80 character limit where the temporary
    /// folder has a long path, as on macOS.
    fn hostile_names(canary: &Path) -> Vec<String> {
        let canary = canary.display();
        [
            "a&b",
            "a|b",
            "a%b",
            "100%",
            "a^b",
            "a\"b",
            "a;b",
            "a & touch {canary}-1",
            "a | touch {canary}-2",
            "a ; touch {canary}-3",
            "$(touch {canary}-4)",
            "`touch {canary}-5`",
            "\"; touch {canary}-6; \"",
            "-x",
            "--help",
            "-p hello",
            "/quit",
            "/resume",
            "%PATH%",
            "$(touch {canary}-7) && echo done",
        ]
        .iter()
        .map(|name| name.replace("{canary}", &canary.to_string()))
        .collect()
    }

    /// SC-010 with the fake on Unix: 20 task names with shell characters, a
    /// leading `-` or `/`. Nothing runs, the name is the one argument after
    /// `--name`, and each name is in the fake's store.
    #[tokio::test]
    async fn sc010_twenty_hostile_task_names_run_nothing_and_are_read_as_no_option() {
        let _shared = share_the_machine().await;
        let mut team = Team::open(&PiScript::default(), None).await;
        let names = hostile_names(Path::new(CANARY));
        assert_eq!(names.len(), HOSTILE_NAME_COUNT);
        for name in &names {
            assert!(
                name.chars().count() <= hierarchy_domain::TASK_NAME_MAX_CHARS,
                "{name:?} is longer than a task name may be"
            );
        }
        for name in &names {
            let (index, id, task_id) = team.run_task(TASK_TEXT, name).await;
            let session_name = format!("{name} {task_id}");
            let run = &team.runs()[index];
            assert_eq!(
                run.arguments.len(),
                NAMED_START_ARGUMENTS,
                "{:?}",
                run.arguments
            );
            assert_eq!(run.argument_after("--name"), Some(session_name.as_str()));
            assert_eq!(
                stored_name_of(&team.office, &id).as_deref(),
                Some(session_name.as_str())
            );
        }
        // A command from a name runs in the agent's working folder.
        let ran: Vec<_> = files_under(Path::new(team.office.work_path()))
            .into_iter()
            .chain(files_under(team.office.records_path()))
            .filter(|path| path.to_string_lossy().contains(&format!("/{CANARY}-")))
            .collect();
        assert!(ran.is_empty(), "a name ran a command: {ran:?}");
        Box::pin(team.office.serving.stop()).await;
    }

    // ----- SC-004: ten agents at a question -----

    /// The crowd scenarios start ten agents each; one at a time keeps a
    /// slow runner from drawing a question late.
    static ONE_CROWD_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    /// Ten `pi` agents with a startup prompt under a lead, started at once,
    /// and one idle agent of another CLI that shows that idle sleep is on.
    struct Crowd {
        office: Office,
        client: Client,
        agents: Vec<String>,
        started: Vec<Instant>,
        idle_agent: String,
        sender: Sender,
        _one_at_a_time: tokio::sync::MutexGuard<'static, ()>,
    }

    impl Crowd {
        async fn open(script: &PiScript) -> Self {
            let one_at_a_time = ONE_CROWD_AT_A_TIME.lock().await;
            let office = open_office(FakeClis::new(), sleeping_options(), script).await;
            office
                .clis
                .add(IDLE_PROGRAM, "printf 'ready\\r\\n'; sleep 60");
            let mut client = office.client().await;
            let idle_agent = client
                .create_agent(&office, "Idle", IDLE_PROGRAM, None)
                .await;
            client.start(&idle_agent).await;
            let mut agents = Vec::new();
            for number in 0..QUESTION_COUNT {
                let additions = json!({"startup_prompt": STARTUP_PROMPT});
                agents.push(
                    client
                        .create_agent(&office, &format!("Agent {number}"), "pi", Some(additions))
                        .await,
                );
            }
            let sender = start_lead_over(&office, &mut client, &agents).await;
            let mut started = Vec::new();
            for agent in &agents {
                client.start(agent).await;
                started.push(Instant::now());
            }
            Self {
                office,
                client,
                agents,
                started,
                idle_agent,
                sender,
                _one_at_a_time: one_at_a_time,
            }
        }

        /// Every agent shows `waiting for input` with an ask (the status
        /// reports `blocked` as a permission ask), within one second of its
        /// question plus what the start of an agent takes.
        async fn wait_for_asks(&mut self) {
            for (agent, started) in self.agents.clone().into_iter().zip(self.started.clone()) {
                let deadline = started
                    + START_SLACK
                    + Duration::from_millis(u64::from(QUESTION_DELAY_MS))
                    + REPORT_LIMIT;
                loop {
                    let hook = hook_of(&mut self.client, &agent).await;
                    if hook["ask_open"] == true {
                        break;
                    }
                    assert!(Instant::now() < deadline, "no ask for {agent}: {hook}");
                    tokio::time::sleep(POLL).await;
                }
                assert_eq!(self.client.status_of(&agent).await, "waiting_for_input");
            }
        }

        /// Sends `DIRECTIVES_PER_AGENT` directives to each agent: every one
        /// of them waits in its queue.
        async fn send_directives(&self) {
            for agent in &self.agents {
                for number in 0..DIRECTIVES_PER_AGENT {
                    let request =
                        json!({"target_agent_id": agent, "text": format!("directive-{number}")});
                    let answer = self.sender.send(request).await;
                    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
                }
            }
        }

        /// 0 sleeps in three times the idle time, with no Needs you item and
        /// no directive that would keep an agent awake on its own, while the
        /// idle agent of another CLI sleeps.
        async fn assert_awake_at_their_questions(&mut self) {
            for agent in self.agents.clone() {
                clear_items(&mut self.client, &agent).await;
            }
            self.client
                .set_setting("idle_sleep_minutes", IDLE_MINUTES)
                .await;
            let idle_agent = self.idle_agent.clone();
            self.client.wait_for_status(&idle_agent, "asleep").await;
            // Five idle minutes pass in half a second, three times over.
            tokio::time::sleep(NOTHING_MORE_WAIT).await;
            for agent in self.agents.clone() {
                assert_eq!(self.client.status_of(&agent).await, "waiting_for_input");
            }
        }

        /// The directives wait, and 0 characters are typed.
        async fn assert_directives_wait(&self) {
            self.send_directives().await;
            assert_nothing_typed_for(&self.office, NOTHING_MORE_WAIT).await;
        }
    }

    /// SC-004 with the fake: a project trust question, a first-time setup
    /// question, and an extension dialog that reports blocked: each of 10
    /// agents shows an ask, no startup prompt and none of 50 directives is
    /// typed, and no agent sleeps.
    #[tokio::test]
    async fn sc004_a_trust_a_setup_and_an_extension_question_hold_all_typing_and_all_sleep() {
        let _shared = share_the_machine().await;
        for question in [
            PiQuestion::Trust,
            PiQuestion::FirstTimeSetup,
            PiQuestion::ExtensionSelect,
        ] {
            let script = PiScript::default()
                .asking(question)
                .asking_after_ms(QUESTION_DELAY_MS);
            let mut crowd = Crowd::open(&script).await;

            crowd.wait_for_asks().await;
            crowd.assert_awake_at_their_questions().await;
            crowd.assert_directives_wait().await;
            Box::pin(crowd.office.serving.stop()).await;
        }
    }

    /// SC-004 with the fake: in 10 extension dialogs during which a tool
    /// prints false idle and done reports and the person gives no input, 0
    /// office characters are typed.
    #[tokio::test]
    async fn sc004_false_idle_and_done_reports_during_a_dialog_type_nothing() {
        let _shared = share_the_machine().await;
        let script = PiScript::default()
            .asking(PiQuestion::ExtensionSelect)
            .asking_after_ms(QUESTION_DELAY_MS)
            .reporting_false_idle_while_asking(FALSE_REPORTS);
        let mut crowd = Crowd::open(&script).await;

        for agent in crowd.agents.clone() {
            crowd
                .client
                .wait_for_status(&agent, "waiting_for_input")
                .await;
        }
        tokio::time::sleep(NOTHING_MORE_WAIT).await;
        crowd.assert_awake_at_their_questions().await;
        crowd.assert_directives_wait().await;
        Box::pin(crowd.office.serving.stop()).await;
    }

    /// SC-004 with the fake: in 10 custom extension dialogs that wait for
    /// the person and send no blocked report, 0 office characters are typed,
    /// the startup prompt and the directives included.
    #[tokio::test]
    async fn sc004_custom_dialogs_without_a_blocked_report_type_nothing() {
        let _shared = share_the_machine().await;
        let script = PiScript::default().asking_custom_dialog_after_ms(QUESTION_DELAY_MS);
        let mut crowd = Crowd::open(&script).await;
        for agent in crowd.agents.clone() {
            crowd
                .client
                .wait_for_status(&agent, "waiting_for_input")
                .await;
        }

        crowd.assert_directives_wait().await;
        Box::pin(crowd.office.serving.stop()).await;
    }
}

#[cfg(windows)]
mod windows_scenarios {
    use std::fs;
    use std::time::{Duration, Instant};

    use hierarchy_domain::Role;
    use serde_json::json;

    use crate::support::fake_cli::{FakeClis, print_then_wait};
    use crate::support::lead::{Sender, place};
    use crate::support::office_client::{Office, recording_body, wait_for, wait_for_records};

    const QUIET_PERIOD_MS: u64 = 400;
    const LIMIT: Duration = Duration::from_secs(45);
    const POLL: Duration = Duration::from_millis(100);
    const TASK_TEXT: &str = "fix the login form";
    /// A name that the command host of a batch file reads.
    const HOSTILE_NAME: &str = "fix & echo owned";
    const LEAD_PINGS: u32 = 600;
    /// The member's own start, then the start of its task session.
    const TASK_START_RECORDS: usize = 2;

    /// SC-010 on Windows: a `.cmd` Pi starts a task session without the name
    /// (the command host would read `&`), and the line of the session is
    /// marked "name not in the CLI".
    #[tokio::test]
    async fn sc010_a_cmd_pi_starts_a_task_session_without_the_name_and_marks_it() {
        let office = Office::open_with_options_and_quiet_period(
            FakeClis::new(),
            office_harnessd::server::ServerOptions::default(),
            QUIET_PERIOD_MS,
        )
        .await;
        let records = office.records_path().to_path_buf();
        let folder = records.display();
        office
            .clis
            .add("pi", &recording_body(&records, &print_then_wait("ready")));
        office.clis.add(
            "lead-cli",
            &format!(
                "set > \"{folder}\\env.part\"\r\nmove /y \"{folder}\\env.part\" \"{folder}\\env\" >nul\r\nping -n {LEAD_PINGS} 127.0.0.1 >nul"
            ),
        );
        let mut client = office.client().await;
        let lead = client.create_agent(&office, "Lead", "lead-cli", None).await;
        let member = client.create_agent(&office, "Member", "pi", None).await;
        place(&office, &lead, Role::Ceo, None);
        place(&office, &member, Role::Lead, Some(&lead));
        client.start(&member).await;
        client.wait_for_status(&member, "waiting_for_input").await;
        client.start(&lead).await;
        let environment = wait_for("the lead's environment", || {
            fs::read_to_string(records.join("env")).ok()
        })
        .await;
        let sender = Sender::from_environment(&environment);

        let answer = sender
            .send(json!({
                "target_agent_id": member,
                "text": TASK_TEXT,
                "task_name": HOSTILE_NAME,
            }))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");

        let deadline = Instant::now() + LIMIT;
        let task_session_id = loop {
            let sessions = client.sessions(&member).await;
            let started_unnamed = sessions
                .iter()
                .find(|session| session["task_id"] == "T-1")
                .filter(|line| line["name_in_cli"] == false)
                .and_then(|line| line["cli_session_id"].as_str().map(str::to_owned));
            if let Some(id) = started_unnamed {
                break id;
            }
            assert!(Instant::now() < deadline, "no started unnamed task session");
            tokio::time::sleep(POLL).await;
        };
        let records = wait_for_records(&records, TASK_START_RECORDS).await;
        let task_start = &records[TASK_START_RECORDS - 1].arguments;
        let session_id = task_start
            .iter()
            .position(|argument| argument == "--session-id")
            .and_then(|at| task_start.get(at + 1));
        assert_eq!(session_id, Some(&task_session_id), "{task_start:?}");
        assert!(
            !task_start.iter().any(|argument| argument == "--name"),
            "the task start held the name option: {task_start:?}"
        );
        office.serving.stop().await;
    }
}
