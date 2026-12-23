// SPDX-License-Identifier: AGPL-3.0-or-later

//! The shim (0080 D5, as amended): it stays in the namespaces it was started
//! in and runs the namespace steps in a stage, its child. When the stage
//! tells that the session started hidden, the shim relays a stop to it and
//! ends as it did. When the stage names a cause, the agent still starts
//! (A2): the shim becomes the program, not hidden, with the same pid. The
//! shim tells the server which, on the status channel, before it relays or
//! becomes the program, so the status comes from the session's first
//! process and from nothing else.

use std::os::fd::AsRawFd;
use std::process::ExitCode;

use agent_infrastructure::services::NOT_STARTED_UNHIDDEN;

use nix::fcntl::OFlag;
use nix::unistd::pipe2;

use super::exec;
use super::pipes::{inherit, read_verdict};
use super::relay::relay;
use super::signals::read_signals;
use super::steps::next_step;
use crate::confine::CONFINE_STAGE;
use crate::confine::arguments::ShimArguments;
use crate::confine::cause::{Cause, STARTED};
use crate::confine::session_files::SessionFiles;
use crate::confine::status_channel;

/// Runs the shim; a probe ends as its stage did.
pub fn run(arguments: &ShimArguments) -> ExitCode {
    let Ok(signals) = read_signals() else {
        return start_unhidden(arguments, Cause::Unexpected);
    };
    let Ok((verdict_read, verdict_write)) = pipe2(OFlag::O_CLOEXEC) else {
        return start_unhidden(arguments, Cause::Unexpected);
    };
    if inherit(&verdict_write).is_err() {
        return start_unhidden(arguments, Cause::Unexpected);
    }
    let stage_arguments = ShimArguments {
        verdict_fd: Some(verdict_write.as_raw_fd()),
        ..arguments.clone()
    };
    let spawned = next_step()
        .arg(CONFINE_STAGE)
        .args(stage_arguments.to_arguments())
        .spawn();
    drop(verdict_write);
    let Ok(mut stage) = spawned else {
        return start_unhidden(arguments, Cause::Unexpected);
    };
    match read_verdict(verdict_read) {
        Ok(()) => {
            status_channel::tell(arguments.status_address.as_ref(), STARTED);
            relay(stage, signals)
        }
        Err(_) if arguments.is_probe => relay(stage, signals),
        Err(cause) => {
            let _ = stage.wait();
            start_unhidden(arguments, cause)
        }
    }
}

/// Tells the server the cause, then becomes the program, not hidden. A
/// probe has no program and gives the code of the cause.
fn start_unhidden(arguments: &ShimArguments, cause: Cause) -> ExitCode {
    if arguments.is_probe {
        return ExitCode::from(cause.exit_code());
    }
    if arguments.only_hidden {
        eprintln!("office-harnessd: {NOT_STARTED_UNHIDDEN}: {}", cause.name());
        return ExitCode::from(cause.exit_code());
    }
    let mut files = SessionFiles::open(arguments);
    files.write_pid(std::process::id());
    status_channel::tell(arguments.status_address.as_ref(), cause.name());
    exec::run(&arguments.program)
}
