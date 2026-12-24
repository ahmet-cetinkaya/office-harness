// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use super::run_hidden;
use crate::confine::arguments::ShimArguments;
use crate::confine::cause::Cause;
use crate::confine::status_channel::StatusListener;

const WAIT: Duration = Duration::from_secs(5);

/// The hiding is off in this version, so only this test reaches the path.
#[test]
fn a_missing_data_folder_is_told_to_the_server_when_the_hiding_is_on() {
    let scratch = tempfile::tempdir().expect("scratch folder");
    let listener = StatusListener::bind().expect("bind");
    let arguments = ShimArguments {
        is_probe: false,
        prints_profile: false,
        only_hidden: false,
        data_folder: scratch.path().join("missing"),
        pid_file: None,
        status_address: Some(listener.address().into()),
        instructions_file: None,
        verdict_fd: None,
        program: vec![PathBuf::from("/usr/bin/true").into()],
    };

    let shim = thread::spawn(move || run_hidden(&arguments));

    let status = listener.receive(std::process::id(), WAIT);
    assert_eq!(status, Cause::FolderNotFound.name());
    let _ = shim.join().expect("the shim ends without a program");
}
