// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::atomic::AtomicBool;

use super::*;
use crate::config::Config;

const RACE_ROUNDS: usize = 200;
const CLAIMING_TASKS: usize = 50;
const SHORT_SETTLE_WAIT: Duration = Duration::from_millis(30);
const QUIET: Duration = Duration::from_millis(100);
const PATIENCE: Duration = Duration::from_secs(5);

struct Fixture {
    book: WakeBook,
    stopping: StoppingFlag,
    log_path: std::path::PathBuf,
    _folder: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::with_settle_wait(SETTLE_WAIT)
    }

    fn with_settle_wait(settle_wait: Duration) -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = Config {
            data_folder: folder.path().join("office"),
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        let stopping = StoppingFlag::new(AtomicBool::new(false));
        Self {
            book: WakeBook::with_settle_wait(log, Arc::clone(&stopping), settle_wait),
            stopping,
            log_path: config.log_path(),
            _folder: folder,
        }
    }

    fn log(&self) -> String {
        fs::read_to_string(&self.log_path).expect("log text")
    }

    async fn start(&self, cause: WakeCause) -> WakeTicket {
        match self.book.claim(agent(), cause).await {
            Claim::Started(ticket) => ticket,
            Claim::Joined { .. } => panic!("the claim joined a wake"),
        }
    }
}

fn agent() -> AgentId {
    AgentId::from_u128(7)
}

fn directive() -> WakeCause {
    WakeCause::Directive {
        sender: AgentId::from_u128(1),
        sender_name: "Lead".to_owned(),
    }
}

fn report() -> WakeCause {
    WakeCause::Report {
        sender: AgentId::from_u128(2),
        sender_name: "Member".to_owned(),
    }
}

fn schedule() -> WakeCause {
    WakeCause::Schedule(ScheduleId::from_u128(3))
}

fn joined_now(claim: &Claim) -> bool {
    matches!(
        claim,
        Claim::Joined {
            joined_now: true,
            ..
        }
    )
}

fn is_joined_and_not_now(claim: &Claim) -> bool {
    matches!(
        claim,
        Claim::Joined {
            joined_now: false,
            ..
        }
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn fifty_tasks_claim_one_agent_and_exactly_one_starts() {
    let fixture = Fixture::new();
    let mut tasks = Vec::new();
    for _ in 0..CLAIMING_TASKS {
        let book = fixture.book.clone();
        tasks.push(tokio::spawn(async move {
            book.claim(agent(), directive()).await
        }));
    }

    let mut started = Vec::new();
    let mut joined = 0;
    for task in tasks {
        match task.await.expect("claim task") {
            Claim::Started(ticket) => started.push(ticket),
            Claim::Joined { .. } => joined += 1,
        }
    }

    assert_eq!(started.len(), 1);
    assert_eq!(joined, CLAIMING_TASKS - 1);
}

#[tokio::test]
async fn a_claim_during_settling_waits_for_finish_and_then_starts() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    assert!(fixture.book.mark_settling(&ticket));
    let book = fixture.book.clone();
    let mut claim = tokio::spawn(async move { book.claim(agent(), report()).await });

    assert!(timeout(QUIET, &mut claim).await.is_err(), "claim waits");
    ticket.finish(None);

    let claimed = timeout(PATIENCE, claim)
        .await
        .expect("claim ends")
        .expect("claim task");
    assert!(matches!(claimed, Claim::Started(_)));
}

#[tokio::test]
async fn a_claim_that_waits_past_the_settle_wait_logs_and_still_starts_after_finish() {
    let fixture = Fixture::with_settle_wait(SHORT_SETTLE_WAIT);
    let ticket = fixture.start(directive()).await;
    assert!(fixture.book.mark_settling(&ticket));
    let book = fixture.book.clone();
    let claim = tokio::spawn(async move { book.claim(agent(), report()).await });

    tokio::time::sleep(SHORT_SETTLE_WAIT * 4).await;
    assert!(fixture.log().contains("is still settling"));
    ticket.finish(None);

    let claimed = timeout(PATIENCE, claim)
        .await
        .expect("claim ends")
        .expect("claim task");
    assert!(matches!(claimed, Claim::Started(_)));
}

#[tokio::test]
async fn a_finish_between_the_look_and_the_wait_is_not_missed() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    assert!(fixture.book.mark_settling(&ticket));
    let Look::Settling(mut ended) = fixture.book.look(agent(), &report(), Asker::Anyone) else {
        panic!("the wake is settling");
    };

    ticket.finish(None);

    timeout(PATIENCE, fixture.book.wait_until_ended(agent(), &mut ended))
        .await
        .expect("the finish was seen");
}

#[tokio::test]
async fn a_finish_with_an_old_generation_removes_nothing() {
    let fixture = Fixture::new();
    let old = fixture.start(directive()).await;
    let removed = fixture.book.remove(old.key());
    assert!(removed.is_some());
    let newer = fixture.start(report()).await;

    old.finish(None);

    assert!(
        fixture.book.stage(agent()).is_some(),
        "the newer wake stays"
    );
    newer.finish(None);
    assert!(fixture.book.stage(agent()).is_none());
}

#[tokio::test]
async fn a_finish_frees_the_agent_and_runs_no_drop_handler() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;

    ticket.finish(None);

    assert!(fixture.book.stage(agent()).is_none());
    assert!(!fixture.log().contains("without a finish"));
    assert!(matches!(
        fixture.book.claim(agent(), report()).await,
        Claim::Started(_)
    ));
}

#[tokio::test]
async fn a_dropped_ticket_frees_the_agent_and_logs_an_error() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;

    drop(ticket);

    assert!(fixture.book.stage(agent()).is_none());
    assert!(fixture.log().contains("without a finish"));
}

#[tokio::test]
async fn a_dropped_ticket_logs_no_error_while_the_server_stops() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    fixture.stopping.store(true, Ordering::SeqCst);

    drop(ticket);

    assert!(fixture.book.stage(agent()).is_none());
    assert!(!fixture.log().contains("without a finish"));
}

#[tokio::test]
async fn a_joined_caller_reads_the_final_result_that_finish_sent() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    let Claim::Joined { ended, .. } = fixture.book.claim(agent(), report()).await else {
        panic!("the claim joins");
    };

    ticket.finish(Some(ResumeResult::Continued));

    assert_eq!(ended.result().await, Some(ResumeResult::Continued));
}

#[tokio::test]
async fn a_joined_caller_reads_none_for_a_wake_that_ended_with_no_final_result() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    let Claim::Joined { ended, .. } = fixture.book.claim(agent(), report()).await else {
        panic!("the claim joins");
    };

    ticket.finish(None);

    assert_eq!(ended.result().await, None);
}

#[tokio::test]
async fn a_joined_caller_reads_none_when_the_ticket_was_dropped() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    let Claim::Joined { ended, .. } = fixture.book.claim(agent(), report()).await else {
        panic!("the claim joins");
    };

    drop(ticket);

    assert_eq!(ended.result().await, None);
}

#[tokio::test]
async fn the_person_with_no_wake_starts_one() {
    let fixture = Fixture::new();

    let claim = fixture
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;

    assert!(matches!(claim, Claim::Started(_)));
}

#[tokio::test]
async fn the_person_joins_a_wake_on_directive_once() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;

    let first = fixture
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;
    let second = fixture
        .book
        .claim_for_person(agent(), WakeCause::Answer)
        .await;

    assert!(joined_now(&first));
    assert!(is_joined_and_not_now(&second));
    assert!(fixture.book.person_joined(&ticket));
}

#[tokio::test]
async fn the_person_joins_no_other_wake_now() {
    for cause in [WakeCause::Person, WakeCause::Answer, schedule()] {
        let fixture = Fixture::new();
        let ticket = fixture.start(cause).await;

        let claim = fixture
            .book
            .claim_for_person(agent(), WakeCause::Person)
            .await;

        assert!(is_joined_and_not_now(&claim));
        ticket.finish(None);
    }
}

#[tokio::test]
async fn the_person_waits_while_the_wake_settles_and_then_starts() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    assert!(fixture.book.begin_settle(&ticket));
    let book = fixture.book.clone();
    let mut claim =
        tokio::spawn(async move { book.claim_for_person(agent(), WakeCause::Person).await });

    assert!(timeout(QUIET, &mut claim).await.is_err(), "claim waits");
    ticket.finish(None);

    let claimed = timeout(PATIENCE, claim)
        .await
        .expect("claim ends")
        .expect("claim task");
    assert!(matches!(claimed, Claim::Started(_)));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_person_claims_make_a_wake_on_directive_the_persons_exactly_once() {
    for round in 0..RACE_ROUNDS {
        let fixture = Fixture::new();
        let ticket = fixture.start(directive()).await;
        let person = {
            let book = fixture.book.clone();
            tokio::spawn(async move { book.claim_for_person(agent(), WakeCause::Person).await })
        };
        let answer = {
            let book = fixture.book.clone();
            tokio::spawn(async move { book.claim_for_person(agent(), WakeCause::Answer).await })
        };
        let other = {
            let book = fixture.book.clone();
            tokio::spawn(async move { book.claim(agent(), report()).await })
        };

        let claims = [
            person.await.expect("person claim"),
            answer.await.expect("answer claim"),
            other.await.expect("directive claim"),
        ];

        assert!(fixture.book.person_joined(&ticket), "round {round}");
        let joined_count = claims.iter().filter(|claim| joined_now(claim)).count();
        assert_eq!(joined_count, 1, "round {round}");
    }
}

#[tokio::test]
async fn begin_settle_after_the_person_joined_answers_false_and_marks_nothing() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    fixture
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;

    assert!(!fixture.book.begin_settle(&ticket));

    // The wake is not settling, so a claim joins at once.
    let claim = timeout(PATIENCE, fixture.book.claim(agent(), report()))
        .await
        .expect("claim ends");
    assert!(matches!(claim, Claim::Joined { .. }));
}

#[tokio::test]
async fn mark_settling_marks_a_joined_wake() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    fixture
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;

    assert!(fixture.book.mark_settling(&ticket));

    let book = fixture.book.clone();
    let mut claim = tokio::spawn(async move { book.claim(agent(), report()).await });
    assert!(timeout(QUIET, &mut claim).await.is_err(), "claim waits");
    ticket.finish(None);
    assert!(matches!(
        timeout(PATIENCE, claim)
            .await
            .expect("claim ends")
            .expect("claim task"),
        Claim::Started(_)
    ));
}

#[tokio::test]
async fn a_person_entry_makes_the_wake_the_persons() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;

    let _joined = SettleMark::new(&ticket, SettleKind::BeginSettle).person_entry();

    assert!(fixture.book.person_joined(&ticket));
    assert!(!fixture.book.begin_settle(&ticket));
}

#[tokio::test]
async fn the_stage_follows_the_ticket_and_ends_with_the_wake() {
    let fixture = Fixture::new();
    let ticket = fixture.start(directive()).await;
    assert_eq!(fixture.book.stage(agent()), Some(WakeStage::Waking));

    fixture.book.set_stage(&ticket, WakeStage::Checking);
    assert_eq!(fixture.book.stage(agent()), Some(WakeStage::Checking));

    ticket.finish(None);
    assert_eq!(fixture.book.stage(agent()), None);
}
