// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::{CliAdapter, SessionTracking};
use agent_application::common::models::{SessionCommand, SessionPlan, SignIn, TrackingRequest};

use super::agy_sessions::{AgyLayout, conversations_folder};
use super::codex_sessions::{AttributionTiming, PendingStarts, SessionFileTracking};
use super::command_builder::{continue_command, new_session_command};

/// `agy` (Antigravity CLI 1.4) does not take an id at the start: it makes
/// the conversation at the first submit, so the id is found by reading its
/// conversation files before and after the start (read only, FR-021). A
/// conversation continues with `--conversation <id>`.
/// `agy` has no sign-in status command; when it is not signed in, it says so
/// and asks for a login method. Only that question tells: a
/// signed-in `agy` 1.5.29 also says "You are currently not signed in. Signing
/// in..." for about a second at a start.
const SIGN_IN: SignIn = SignIn {
    cli: "agy",
    status: None,
    screen_words: &["select login method"],
};

pub struct AgyAdapter {
    timing: AttributionTiming,
    pending: Arc<PendingStarts>,
}

impl AgyAdapter {
    #[must_use]
    pub fn new(timing: AttributionTiming) -> Self {
        Self {
            timing,
            pending: Arc::new(PendingStarts::default()),
        }
    }
}

impl CliAdapter for AgyAdapter {
    fn supports_continue(&self) -> bool {
        true
    }

    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand {
        new_session_command(plan, &[], None)
    }

    fn continue_session(
        &self,
        plan: &SessionPlan<'_>,
        cli_session_id: &str,
    ) -> Option<SessionCommand> {
        Some(continue_command(plan, &["--conversation", cli_session_id]))
    }

    fn track_new_session(&self, request: &TrackingRequest<'_>) -> Option<Box<dyn SessionTracking>> {
        let folder = conversations_folder(request.environment)?;
        Some(Box::new(SessionFileTracking::begin(
            &AgyLayout,
            folder,
            request.working_folder,
            self.timing,
            &self.pending,
        )))
    }

    fn sign_in(&self) -> SignIn {
        SIGN_IN
    }
}
