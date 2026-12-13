// SPDX-License-Identifier: AGPL-3.0-or-later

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
