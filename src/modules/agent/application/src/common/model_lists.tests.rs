// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use agent_domain::entities::AdditionsRecord;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{EnvEntry, OfficeAdditions};

use super::*;
use crate::test_support::{Office, absolute_folder};

const PROGRAM: ModelListProgram = ModelListProgram::Codex;
const WAIT_LIMIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(5);

type Outcome = Result<Vec<ListedModel>, ModelListFailure>;

/// Gives one outcome after the other and writes down the variables it got.
struct FakeRunner {
    outcomes: Mutex<Vec<Outcome>>,
    calls: Mutex<Vec<Vec<(String, String)>>>,
    /// A run waits for one message here before it ends.
    gate: Option<Mutex<mpsc::Receiver<()>>>,
}

impl FakeRunner {
    fn giving(outcomes: Vec<Outcome>) -> Self {
        Self {
            outcomes: Mutex::new(outcomes),
            calls: Mutex::default(),
            gate: None,
        }
    }

    fn calls(&self) -> Vec<Vec<(String, String)>> {
        self.calls.lock().expect("calls").clone()
    }
}

impl ModelListRunner for FakeRunner {
    fn run(&self, _program: ModelListProgram, variables: &[(String, String)]) -> Outcome {
        self.calls.lock().expect("calls").push(variables.to_vec());
        if let Some(gate) = &self.gate {
            gate.lock()
                .expect("gate")
                .recv_timeout(WAIT_LIMIT)
                .expect("released");
        }
        self.outcomes.lock().expect("outcomes").remove(0)
    }
}

#[derive(Default)]
struct MovedClock(AtomicI64);

impl MovedClock {
    fn advance(&self, time: Duration) {
        let millis = i64::try_from(time.as_millis()).expect("millis");
        self.0.fetch_add(millis, Ordering::SeqCst);
    }
}

impl Clock for MovedClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst))
    }
}

struct Setup {
    office: Office,
    runner: Arc<FakeRunner>,
    clock: Arc<MovedClock>,
    lists: ModelLists,
}

fn setup(runner: FakeRunner) -> Setup {
    let office = Office::new();
    let runner = Arc::new(runner);
    let clock = Arc::new(MovedClock::default());
    let lists = ModelLists::new(
        Arc::clone(&office.agents) as Arc<dyn AgentStore>,
        Arc::clone(&office.additions) as Arc<dyn AdditionsStore>,
        Arc::clone(&runner) as Arc<dyn ModelListRunner>,
        Arc::clone(&clock) as Arc<dyn Clock>,
    );
    Setup {
        office,
        runner,
        clock,
        lists,
    }
}

fn models(name: &str) -> Vec<ListedModel> {
    vec![ListedModel {
        name: name.to_owned(),
        label: None,
        levels: Vec::new(),
        default_level: None,
    }]
}

fn names(answer: &ModelListAnswer) -> Vec<&str> {
    answer
        .list
        .iter()
        .flat_map(|list| &list.models)
        .map(|model| model.name.as_str())
        .collect()
}

#[test]
fn a_list_of_at_most_five_minutes_answers_without_a_run() {
    let setup = setup(FakeRunner::giving(vec![Ok(models("a")), Ok(models("b"))]));

    let first = setup.lists.ask(PROGRAM, None, false).expect("answer");
    setup.clock.advance(Duration::from_mins(5));
    let second = setup.lists.ask(PROGRAM, None, false).expect("answer");
    setup.clock.advance(Duration::from_millis(1));
    let third = setup.lists.ask(PROGRAM, None, false).expect("answer");

    assert_eq!(names(&first), ["a"]);
    assert_eq!(second, first);
    assert_eq!(names(&third), ["b"]);
    assert_eq!(setup.runner.calls().len(), 2);
}

#[test]
fn a_refresh_asks_again_at_once() {
    let setup = setup(FakeRunner::giving(vec![Ok(models("a")), Ok(models("b"))]));

    setup.lists.ask(PROGRAM, None, false).expect("answer");
    let refreshed = setup.lists.ask(PROGRAM, None, true).expect("answer");

    assert_eq!(names(&refreshed), ["b"]);
}

#[test]
fn a_failure_keeps_the_last_known_list_and_the_next_opening_asks_again() {
    let setup = setup(FakeRunner::giving(vec![
        Ok(models("a")),
        Err(ModelListFailure::TimedOut),
        Ok(models("b")),
    ]));
    let first = setup.lists.ask(PROGRAM, None, false).expect("answer");
    setup.clock.advance(Duration::from_mins(6));

    let failed = setup.lists.ask(PROGRAM, None, false).expect("answer");
    let next = setup.lists.ask(PROGRAM, None, false).expect("answer");

    assert_eq!(failed.failure, Some(ModelListFailure::TimedOut));
    assert_eq!(failed.list, first.list);
    assert_eq!(next.failure, None);
    assert_eq!(names(&next), ["b"]);
}

#[test]
fn those_who_ask_at_the_same_time_share_one_run() {
    let (release, gate) = mpsc::channel();
    let setup = setup(FakeRunner {
        gate: Some(Mutex::new(gate)),
        ..FakeRunner::giving(vec![Ok(models("a"))])
    });

    let answers: Vec<ModelListAnswer> = thread::scope(|scope| {
        let first = scope.spawn(|| setup.lists.ask(PROGRAM, None, true).expect("answer"));
        let deadline = Instant::now() + WAIT_LIMIT;
        while setup.runner.calls().is_empty() {
            assert!(Instant::now() < deadline, "the first run never began");
            thread::sleep(POLL);
        }
        let second = scope.spawn(|| setup.lists.ask(PROGRAM, None, true).expect("answer"));
        // The second one has to wait: it can only end after the release.
        thread::sleep(Duration::from_millis(500));
        assert!(!second.is_finished());
        release.send(()).expect("release");
        [first, second]
            .into_iter()
            .map(|asking| asking.join().expect("asked"))
            .collect()
    });

    assert_eq!(names(&answers[0]), ["a"]);
    assert_eq!(answers[1], answers[0]);
    assert_eq!(setup.runner.calls().len(), 1);
}

#[test]
fn an_agent_with_variables_of_its_own_gets_a_list_of_its_own() {
    let setup = setup(FakeRunner::giving(vec![Ok(models("a")), Ok(models("b"))]));
    let agent = setup.office.add_agent(
        "Ana",
        "codex",
        &absolute_folder("work"),
        AgentStatus::Stopped,
    );
    let variables = vec![EnvEntry::parse("MY_KEY", Some("one")).expect("entry")];
    let additions = OfficeAdditions::new(Vec::new(), variables, None).expect("additions");
    setup
        .office
        .additions
        .save(
            agent.id,
            &AdditionsRecord {
                additions,
                updated_at: Timestamp::from_unix_millis(0),
            },
        )
        .expect("save");

    let general = setup.lists.ask(PROGRAM, None, false).expect("answer");
    let own = setup
        .lists
        .ask(PROGRAM, Some(agent.id), false)
        .expect("answer");

    assert_eq!(names(&general), ["a"]);
    assert_eq!(names(&own), ["b"]);
    assert_eq!(
        setup.runner.calls(),
        [vec![], vec![("MY_KEY".to_owned(), "one".to_owned())]]
    );
}

#[test]
fn an_unknown_agent_is_refused_and_nothing_runs() {
    let setup = setup(FakeRunner::giving(Vec::new()));

    let refused = setup.lists.ask(PROGRAM, Some(AgentId::generate()), false);

    assert!(matches!(refused, Err(ApplicationError::NotFound(_))));
    assert_eq!(setup.runner.calls().len(), 0);
}
