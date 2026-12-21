// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::File;
use std::os::fd::IntoRawFd;
use std::path::PathBuf;

use nix::unistd::pipe;

use super::{read_release, send_release};

fn round_trip(covered: &[PathBuf]) -> Option<Vec<PathBuf>> {
    let (read_end, write_end) = pipe().expect("pipe");
    send_release(File::from(write_end), covered).expect("send");
    read_release(read_end.into_raw_fd())
}

#[test]
fn the_first_process_reads_the_paths_that_the_stage_sends() {
    let covered = vec![
        PathBuf::from("/office/private"),
        PathBuf::from("/other mount/office/private"),
    ];
    assert_eq!(round_trip(&covered), Some(covered));
}

#[test]
fn a_release_without_paths_reads_as_none_to_check() {
    assert_eq!(round_trip(&[]), Some(Vec::new()));
}

#[test]
fn a_stage_that_ended_before_the_release_is_no_release() {
    let (read_end, write_end) = pipe().expect("pipe");
    drop(write_end);
    assert_eq!(read_release(read_end.into_raw_fd()), None);
}
