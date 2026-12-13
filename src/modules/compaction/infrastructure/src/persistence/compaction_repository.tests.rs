// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::persistence::{COMPACTION_LEDGER_TABLE, COMPACTION_SCRIPTS};

const KEPT_ENDED_RUNS: usize = 20;

fn repository() -> CompactionRepository {
    let connection = Connection::open_in_memory().expect("open");
    for script in COMPACTION_SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    CompactionRepository::new(Arc::new(Mutex::new(connection)))
}

fn agent(number: u128) -> AgentId {
    AgentId::from_u128(number)
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn new_run(agent_id: AgentId) -> NewRun {
    NewRun {
        agent_id,
        trigger: Trigger::ShareLevel,
        actor: RunActor::Office,
        level: ShareLevel::new(60).ok(),
        session_run: Some("session-1".to_owned()),
        share_before: Some(61),
        asked_at: at(100),
    }
}

fn ended_run(repository: &CompactionRepository, agent_id: AgentId, result: RunResult) -> i64 {
    let id = repository.insert_run(&new_run(agent_id)).expect("insert");
    let reason = result.requires_reason().then_some("because");
    repository
        .end_run(id, result, reason, at(200))
        .expect("end");
    id
}

fn kept_ids(repository: &CompactionRepository, agent_id: AgentId) -> Vec<i64> {
    let mut ids: Vec<i64> = repository
        .runs(&agent_id, 1_000)
        .expect("runs")
        .iter()
        .map(|run| run.id)
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn the_ledger_has_its_own_name_and_one_script() {
    assert_eq!(COMPACTION_LEDGER_TABLE, "compaction_schema_version");
    assert_eq!(COMPACTION_SCRIPTS.len(), 1);
}

#[test]
fn a_rule_round_trips_with_every_column() {
    let repository = repository();
    assert_eq!(repository.rule(&agent(1)), Ok(None));
    repository
        .set_share_blocked(&agent(1), Some("cli_unsupported"), at(5))
        .expect("blocked");
    repository
        .save_rule(
            &agent(1),
            ShareLevel::new(60).ok(),
            DailyTime::parse("07:05").ok(),
            at(10),
        )
        .expect("save");
    let stored = repository.rule(&agent(1)).expect("rule").expect("row");
    assert_eq!(stored.rule.share_level.map(ShareLevel::percent), Some(60));
    assert_eq!(stored.rule.daily_time.map(DailyTime::minutes), Some(425));
    assert_eq!(stored.share_blocked.as_deref(), Some("cli_unsupported"));
    assert_eq!(stored.updated_at, at(10));
}

#[test]
fn a_rule_turned_off_keeps_its_row_and_its_blocked_reason() {
    let repository = repository();
    repository
        .set_share_blocked(&agent(1), Some("cli_unsupported"), at(5))
        .expect("blocked");
    repository
        .save_rule(&agent(1), None, None, at(10))
        .expect("save");
    let stored = repository.rule(&agent(1)).expect("rule").expect("row");
    assert!(stored.rule.is_off());
    assert_eq!(stored.share_blocked.as_deref(), Some("cli_unsupported"));
    repository
        .set_share_blocked(&agent(1), None, at(11))
        .expect("clear");
    let cleared = repository.rule(&agent(1)).expect("rule").expect("row");
    assert_eq!(cleared.share_blocked, None);
}

#[test]
fn a_run_round_trips_with_every_column() {
    let repository = repository();
    let id = repository.insert_run(&new_run(agent(1))).expect("insert");
    let asked = repository.runs(&agent(1), 5).expect("runs");
    assert_eq!(asked.len(), 1);
    assert!(asked[0].is_open());
    repository.submit_run(id, at(150), true).expect("submit");
    assert_eq!(
        repository.end_run(id, RunResult::Failed, Some("session ended"), at(200)),
        Ok(true)
    );
    repository.set_share_after(id, 12).expect("share after");
    let run = repository.runs(&agent(1), 5).expect("runs").remove(0);
    assert_eq!(
        run,
        Run {
            id,
            agent_id: agent(1),
            trigger: Trigger::ShareLevel,
            actor: RunActor::Office,
            level: ShareLevel::new(60).ok(),
            session_run: Some("session-1".to_owned()),
            share_before: Some(61),
            asked_at: at(100),
            submitted_at: Some(at(150)),
            session_reports: Some(true),
            result: Some(RunResult::Failed),
            reason: Some("session ended".to_owned()),
            share_after: Some(12),
            ended_at: Some(at(200)),
        }
    );
}

#[test]
fn a_run_that_ended_does_not_end_again() {
    let repository = repository();
    let id = ended_run(&repository, agent(1), RunResult::Done);
    assert_eq!(
        repository.end_run(id, RunResult::Failed, Some("late"), at(300)),
        Ok(false)
    );
    let run = repository.runs(&agent(1), 1).expect("runs").remove(0);
    assert_eq!(run.result, Some(RunResult::Done));
}

#[test]
fn runs_come_newest_first_and_at_most_the_limit() {
    let repository = repository();
    let first = ended_run(&repository, agent(1), RunResult::Done);
    let second = ended_run(&repository, agent(1), RunResult::Done);
    ended_run(&repository, agent(2), RunResult::Done);
    let ids: Vec<i64> = repository
        .runs(&agent(1), 5)
        .expect("runs")
        .iter()
        .map(|run| run.id)
        .collect();
    assert_eq!(ids, vec![second, first]);
    assert_eq!(repository.runs(&agent(1), 1).expect("runs").len(), 1);
}

#[test]
fn the_table_refuses_a_share_level_outside_the_range() {
    let repository = repository();
    for level in [49, 96] {
        let result = repository.connection().execute(
            "INSERT INTO compaction_rules (agent_id, share_level, updated_at) VALUES ('a', ?1, 0)",
            params![level],
        );
        assert!(result.is_err(), "{level}");
    }
}

#[test]
fn the_table_refuses_a_daily_minute_outside_the_day() {
    let repository = repository();
    for minute in [-1, 1440] {
        let result = repository.connection().execute(
            "INSERT INTO compaction_rules (agent_id, daily_minute, updated_at) VALUES ('a', ?1, 0)",
            params![minute],
        );
        assert!(result.is_err(), "{minute}");
    }
}

#[test]
fn the_table_refuses_values_outside_the_sets() {
    let repository = repository();
    for (trigger, actor, result) in [
        ("other", "user", None),
        ("compact_now", "robot", None),
        ("compact_now", "user", Some("lost")),
    ] {
        let inserted = repository.connection().execute(
            "INSERT INTO compaction_runs (agent_id, \"trigger\", actor, asked_at, result, reason) \
             VALUES ('a', ?1, ?2, 0, ?3, 'r')",
            params![trigger, actor, result],
        );
        assert!(inserted.is_err(), "{trigger} {actor} {result:?}");
    }
}

#[test]
fn the_table_refuses_a_session_report_flag_that_is_not_zero_or_one() {
    let repository = repository();
    let result = repository.connection().execute(
        "INSERT INTO compaction_runs (agent_id, \"trigger\", actor, asked_at, session_reports) \
         VALUES ('a', 'compact_now', 'user', 0, 2)",
        [],
    );
    assert!(result.is_err());
}

#[test]
fn a_result_other_than_done_and_sent_needs_a_reason() {
    let repository = repository();
    let id = repository.insert_run(&new_run(agent(1))).expect("insert");
    for result in [
        RunResult::Failed,
        RunResult::Unsubmitted,
        RunResult::Withdrawn,
        RunResult::Skipped,
    ] {
        assert!(
            repository.end_run(id, result, None, at(1)).is_err(),
            "{result:?}"
        );
    }
    assert!(repository.runs(&agent(1), 1).expect("runs")[0].is_open());
    assert_eq!(
        repository.end_run(id, RunResult::Sent, None, at(1)),
        Ok(true)
    );
}

#[test]
fn prune_keeps_the_newest_twenty_ended_runs() {
    let repository = repository();
    let ids: Vec<i64> = (0..25)
        .map(|_| ended_run(&repository, agent(1), RunResult::Failed))
        .collect();
    repository.prune(&agent(1), KEPT_ENDED_RUNS).expect("prune");
    assert_eq!(kept_ids(&repository, agent(1)), ids[5..].to_vec());
}

#[test]
fn prune_keeps_the_newest_done_run_after_twenty_skips() {
    let repository = repository();
    let older_done = ended_run(&repository, agent(1), RunResult::Done);
    let newest_done = ended_run(&repository, agent(1), RunResult::Sent);
    for _ in 0..20 {
        ended_run(&repository, agent(1), RunResult::Skipped);
    }
    repository.prune(&agent(1), KEPT_ENDED_RUNS).expect("prune");
    let kept = kept_ids(&repository, agent(1));
    assert_eq!(kept.len(), 21);
    assert!(kept.contains(&newest_done));
    assert!(!kept.contains(&older_done));
}

#[test]
fn prune_keeps_every_open_run_and_other_agents() {
    let repository = repository();
    let open = repository.insert_run(&new_run(agent(1))).expect("open");
    for _ in 0..25 {
        ended_run(&repository, agent(1), RunResult::Skipped);
    }
    let other = ended_run(&repository, agent(2), RunResult::Skipped);
    repository.prune(&agent(1), KEPT_ENDED_RUNS).expect("prune");
    assert!(kept_ids(&repository, agent(1)).contains(&open));
    assert_eq!(kept_ids(&repository, agent(1)).len(), 21);
    assert_eq!(kept_ids(&repository, agent(2)), vec![other]);
}

#[test]
fn open_runs_lists_only_runs_with_no_result() {
    let repository = repository();
    ended_run(&repository, agent(1), RunResult::Done);
    let open_one = repository.insert_run(&new_run(agent(1))).expect("open");
    let open_two = repository.insert_run(&new_run(agent(2))).expect("open");
    let ids: Vec<i64> = repository
        .open_runs()
        .expect("open")
        .iter()
        .map(|run| run.id)
        .collect();
    assert_eq!(ids, vec![open_one, open_two]);
}

#[test]
fn remove_agent_deletes_the_rule_and_the_runs_of_that_agent_only() {
    let repository = repository();
    repository
        .save_rule(&agent(1), ShareLevel::new(60).ok(), None, at(1))
        .expect("rule");
    repository
        .save_rule(&agent(2), ShareLevel::new(70).ok(), None, at(1))
        .expect("rule");
    ended_run(&repository, agent(1), RunResult::Done);
    repository.insert_run(&new_run(agent(1))).expect("open");
    ended_run(&repository, agent(2), RunResult::Done);
    repository.remove_agent(&agent(1)).expect("remove");
    assert_eq!(repository.rule(&agent(1)), Ok(None));
    assert_eq!(repository.runs(&agent(1), 10), Ok(Vec::new()));
    assert!(repository.rule(&agent(2)).expect("rule").is_some());
    assert_eq!(repository.runs(&agent(2), 10).expect("runs").len(), 1);
}

#[test]
fn a_migration_on_a_scratch_file_keeps_its_rows_after_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    {
        let connection = Connection::open(&path).expect("open");
        for script in COMPACTION_SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        let repository = CompactionRepository::new(Arc::new(Mutex::new(connection)));
        repository
            .save_rule(&agent(1), ShareLevel::new(95).ok(), None, at(1))
            .expect("save");
        ended_run(&repository, agent(1), RunResult::Done);
    }
    let reopened = CompactionRepository::new(Arc::new(Mutex::new(
        Connection::open(&path).expect("reopen"),
    )));
    assert!(reopened.rule(&agent(1)).expect("rule").is_some());
    assert_eq!(reopened.runs(&agent(1), 5).expect("runs").len(), 1);
}
