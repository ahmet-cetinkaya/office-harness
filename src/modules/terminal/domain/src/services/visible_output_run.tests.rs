// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use super::VisibleOutputRun;

fn outputs_complete_a_run(offsets_ms: &[u64]) -> Vec<bool> {
    let start = Instant::now();
    let mut run = VisibleOutputRun::default();
    offsets_ms
        .iter()
        .map(|offset| run.completes_with(start + Duration::from_millis(*offset)))
        .collect()
}

#[test]
fn three_outputs_a_tenth_of_a_second_apart_complete_a_run() {
    assert_eq!(outputs_complete_a_run(&[0, 100, 200]), [false, false, true]);
}

#[test]
fn one_stray_output_does_not_complete_a_run() {
    assert_eq!(outputs_complete_a_run(&[0]), [false]);
}

#[test]
fn a_burst_of_reads_counts_as_one_output() {
    assert_eq!(outputs_complete_a_run(&[0, 3, 10, 40, 90]), [false; 5]);
}

#[test]
fn a_change_about_once_per_second_never_completes_a_run() {
    assert_eq!(
        outputs_complete_a_run(&[0, 600, 1200, 1800, 2400, 3000]),
        [false; 6]
    );
}

#[test]
fn a_run_starts_over_after_it_completes() {
    assert_eq!(
        outputs_complete_a_run(&[0, 100, 200, 300, 400, 500]),
        [false, false, true, false, false, true]
    );
}
