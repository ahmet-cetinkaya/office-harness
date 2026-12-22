// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use agent_application::common::models::SessionProcess;
use terminal_application::common::interfaces::{
    EndOutcome, ProcessHandle, ProcessInspector, ReadError,
};
use terminal_application::common::models::{Mismatch, ProcessIdentity};

use super::leftover_result::{LeftReason, LeftoverResult};

/// How long to wait for a process that the forced end reached. A killed
/// process is gone at once; the wait only covers the OS finishing it.
pub const FORCED_END_WAIT: Duration = Duration::from_secs(2);

/// Sweeps one stored identity (D6): opens the process, ends it through that
/// handle only when every value still matches, first with a request and then
/// by force after `grace`. The match is read again just before each end.
pub fn sweep_identity(
    inspector: &dyn ProcessInspector,
    stored: &SessionProcess,
    grace: Duration,
) -> LeftoverResult {
    let expected = identity_of(stored);
    let handle = match inspector.open(stored.pid) {
        Ok(handle) => handle,
        Err(error) => return LeftoverResult::Left(left_reason(error)),
    };
    // The second read is the one just before the request: the first only
    // decides whether the process is the session's at all.
    let matches_twice = check_match(handle.as_ref(), &expected)
        .and_then(|()| check_match(handle.as_ref(), &expected));
    match matches_twice {
        Ok(()) => request_then_force(handle.as_ref(), &expected, grace),
        Err(LeftReason::NotReadable) => LeftoverResult::Left(unreadable_reason(handle.as_ref())),
        Err(reason) => LeftoverResult::Left(reason),
    }
}

/// Why an unreadable process is left. One that is exiting cannot be read
/// either, because its command line goes before its state does, so it gets a
/// short wait first. Otherwise the person is told that a process may still run
/// when none does.
fn unreadable_reason(handle: &dyn ProcessHandle) -> LeftReason {
    if handle.wait_for_exit(FORCED_END_WAIT) {
        LeftReason::NotRunning
    } else {
        LeftReason::NotReadable
    }
}

fn identity_of(stored: &SessionProcess) -> ProcessIdentity {
    ProcessIdentity {
        pid: stored.pid,
        started_at: stored.started_at,
        command_hash: stored.command_hash,
        command_display: stored.command_display.clone(),
        boot: stored.boot.clone(),
    }
}

/// The reasons keep the order of the plan (D2): not readable and not
/// running come from the read, the rest from `ProcessIdentity::mismatch`.
fn check_match(handle: &dyn ProcessHandle, expected: &ProcessIdentity) -> Result<(), LeftReason> {
    match handle.identity() {
        Err(error) => Err(left_reason(error)),
        Ok(live) => expected
            .mismatch(&live)
            .map_or(Ok(()), |mismatch| Err(LeftReason::Mismatch(mismatch))),
    }
}

fn left_reason(error: ReadError) -> LeftReason {
    match error {
        ReadError::NotRunning => LeftReason::NotRunning,
        ReadError::NotReadable => LeftReason::NotReadable,
    }
}

fn request_then_force(
    handle: &dyn ProcessHandle,
    expected: &ProcessIdentity,
    grace: Duration,
) -> LeftoverResult {
    match handle.request_end() {
        Err(error) => return LeftoverResult::CouldNotEnd(error),
        Ok(EndOutcome::Gone) => return LeftoverResult::Ended,
        Ok(EndOutcome::Delivered) if handle.wait_for_exit(grace) => return LeftoverResult::Ended,
        // No polite request exists here: the check just before it is the
        // one that holds for the forced end.
        Ok(EndOutcome::Delivered | EndOutcome::Unsupported) => {}
    }
    if let Err(result) = recheck_before_force(handle, expected) {
        return result;
    }
    force(handle)
}

/// The process outlived the request, so it is read again. A process that is
/// gone, or that is another run now (an id handed out again on a system
/// without a handle), counts as ended and gets no force. A process that
/// cannot be read now is often one that is exiting (its command line goes
/// before its state does), so it gets a short wait before it counts as stuck.
fn recheck_before_force(
    handle: &dyn ProcessHandle,
    expected: &ProcessIdentity,
) -> Result<(), LeftoverResult> {
    match check_match(handle, expected) {
        Ok(()) => Ok(()),
        Err(LeftReason::NotRunning | LeftReason::Mismatch(Mismatch::OtherStartTime)) => {
            Err(LeftoverResult::Ended)
        }
        Err(LeftReason::NotReadable) if handle.wait_for_exit(FORCED_END_WAIT) => {
            Err(LeftoverResult::Ended)
        }
        Err(reason) => Err(LeftoverResult::CouldNotEnd(format!(
            "the process changed after the end request: {}",
            reason.text()
        ))),
    }
}

fn force(handle: &dyn ProcessHandle) -> LeftoverResult {
    match handle.force_end() {
        Err(error) => LeftoverResult::CouldNotEnd(error),
        Ok(EndOutcome::Gone) => LeftoverResult::Ended,
        Ok(EndOutcome::Delivered) if handle.wait_for_exit(FORCED_END_WAIT) => {
            LeftoverResult::EndedByForce
        }
        Ok(EndOutcome::Delivered) => {
            LeftoverResult::CouldNotEnd("still running after the forced end".to_owned())
        }
        Ok(EndOutcome::Unsupported) => {
            LeftoverResult::CouldNotEnd("the OS has no way to end the process".to_owned())
        }
    }
}

#[cfg(test)]
#[path = "identity_sweep.tests.rs"]
mod tests;
