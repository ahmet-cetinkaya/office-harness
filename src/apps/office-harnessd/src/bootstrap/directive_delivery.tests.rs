// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::mpsc;

use super::*;

#[test]
fn the_checkpoint_is_due_every_thirty_seconds_and_not_before() {
    let began = Instant::now();
    let mut timer = CheckpointTimer::started_at(began);

    assert!(!timer.is_due(began));
    assert!(!timer.is_due(began + Duration::from_secs(29)));
    assert!(timer.is_due(began + COUNT_CHECKPOINT));
    assert!(!timer.is_due(began + COUNT_CHECKPOINT + Duration::from_secs(29)));
    assert!(timer.is_due(began + COUNT_CHECKPOINT * 2));
}

/// An agent whose CLI shows nothing for 2 seconds holds back no other agent,
/// and gets no second round meanwhile.
#[test]
fn a_round_waits_for_no_other_target_and_runs_once_per_target() {
    const LIMIT: Duration = Duration::from_secs(10);
    let rounds = Rounds::default();
    let (slow, other) = (AgentId::generate(), AgentId::generate());
    let (finish_slow, slow_may_finish) = mpsc::channel::<()>();
    let (report, ended) = mpsc::channel();

    let slow_ended = report.clone();
    rounds.start(slow, move || {
        let _ = slow_may_finish.recv();
        slow_ended.send("slow").expect("reported");
    });
    let second_ended = report.clone();
    rounds.start(slow, move || {
        second_ended.send("second").expect("reported");
    });
    let other_ended = report.clone();
    rounds.start(other, move || {
        other_ended.send("other").expect("reported");
    });

    assert_eq!(ended.recv_timeout(LIMIT), Ok("other"));
    finish_slow.send(()).expect("still running");
    assert_eq!(ended.recv_timeout(LIMIT), Ok("slow"));
    let deadline = Instant::now() + LIMIT;
    while rounds.locked().contains(&slow) {
        assert!(Instant::now() < deadline, "the round never ended");
        thread::sleep(Duration::from_millis(1));
    }
    rounds.start(slow, move || report.send("again").expect("reported"));
    assert_eq!(ended.recv_timeout(LIMIT), Ok("again"));
}

#[test]
fn a_round_that_panics_ends_too() {
    let rounds = Rounds::default();
    let target = AgentId::generate();
    rounds.start(target, || panic!("the round fails"));

    let deadline = Instant::now() + Duration::from_secs(10);
    while rounds.locked().contains(&target) {
        assert!(Instant::now() < deadline, "the round never ended");
        thread::sleep(Duration::from_millis(1));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_stop_wait_does_not_block_the_runtime_thread() {
    const WAIT: Duration = Duration::from_millis(300);
    let ticker = tokio::spawn(async {
        let mut ticks = 0_u32;
        while ticks < 3 {
            tokio::task::yield_now().await;
            ticks += 1;
        }
        Instant::now()
    });
    let started = Instant::now();

    let problems = blocking_stop(|| {
        thread::sleep(WAIT);
        vec!["waited".to_owned()]
    })
    .await;

    let ticked_at = ticker.await.expect("the ticker ends");
    assert_eq!(problems, ["waited"]);
    assert!(
        ticked_at.duration_since(started) < WAIT,
        "the runtime thread was blocked while the stop waited"
    );
}
