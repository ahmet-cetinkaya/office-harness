// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use agent_domain::services::BriefingWay;
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::actor_scope::ActorScope;
use crate::common::briefing_option::{BriefingOption, PendingGift};
use crate::common::errors::{ApplicationError, PortError};
use crate::common::hook_options_gate::OPTIONS_RETRY_WINDOW;
use crate::common::interfaces::{Briefings, FailureReporter};
use crate::common::models::{AgentAction, GivenBriefing};

/// When a passed briefing counts as given. The exit of a run that refused it
/// is judged a moment after the retry window at the latest.
const GIVEN_AFTER: Duration = OPTIONS_RETRY_WINDOW.saturating_add(Duration::from_secs(1));

/// Keeps the row and the record entry of each briefing that a session start
/// gave (0068 D7). A briefing passed as start instructions waits until the CLI
/// can no longer refuse it, because the record cannot take an entry back
/// (0106/FR-003). Clones share what waits.
#[derive(Clone)]
pub struct BriefingGifts {
    briefings: Arc<dyn Briefings>,
    journal: ActionJournal,
    failures: Arc<dyn FailureReporter>,
    option: BriefingOption,
    /// Held while a waiting briefing is written, so it is recorded once and
    /// a reader finds it either waiting or kept.
    writing: Arc<Mutex<()>>,
}

impl BriefingGifts {
    #[must_use]
    pub fn new(
        briefings: Arc<dyn Briefings>,
        journal: ActionJournal,
        failures: Arc<dyn FailureReporter>,
        option: BriefingOption,
    ) -> Self {
        Self {
            briefings,
            journal,
            failures,
            option,
            writing: Arc::default(),
        }
    }

    /// The start gave `given`. A row that cannot be kept leaves the section
    /// without it, which the next start tries again; the gift is recorded all
    /// the same, because it reached the CLI.
    pub(crate) fn keep_start(&self, given: GivenBriefing) {
        self.settle(given.agent_id);
        let detail = match &given.reason {
            Some(reason) => format!("{}: {reason}", given.way.as_str()),
            None => given.way.as_str().to_owned(),
        };
        if given.way == BriefingWay::StartInstructions {
            self.option.hold(PendingGift {
                given,
                detail,
                passed_at: Instant::now(),
            });
        } else {
            self.write(&given, &detail);
        }
    }

    /// Writes the briefing of the agent that waits, if one does: the CLI took
    /// it, or its run ended for another reason.
    pub fn settle(&self, agent_id: AgentId) {
        let _turn = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(gift) = self.option.pending(agent_id) else {
            return;
        };
        self.write(&gift.given, &gift.detail);
        self.option.forget_pending(agent_id);
    }

    /// Writes every briefing that its CLI can no longer refuse.
    pub fn settle_due(&self) {
        for agent_id in self.option.pending_since(GIVEN_AFTER) {
            self.settle(agent_id);
        }
    }

    fn write(&self, given: &GivenBriefing, detail: &str) {
        if let Err(error) = self.briefings.record_given(given) {
            self.report_unkept(&error);
        }
        if given.way != BriefingWay::None {
            self.record(given.agent_id, detail);
        }
    }

    /// A disk failure raises the storage alert; an agent deleted during the
    /// start has no row to keep; anything else goes to the log.
    fn report_unkept(&self, error: &ApplicationError) {
        match error {
            ApplicationError::NotFound(_) => {}
            ApplicationError::Storage {
                message,
                is_disk_failure,
            } => self.failures.report(&PortError::Storage {
                message: message.clone(),
                is_disk_failure: *is_disk_failure,
            }),
            other => self
                .failures
                .note(&format!("the given briefing was not kept: {other}")),
        }
    }

    fn record(&self, agent_id: AgentId, detail: &str) {
        let _office = ActorScope::enter(kernel::Actor::Office);
        if let Err(error) =
            self.journal
                .record_detailed(agent_id, AgentAction::BriefingGiven, None, Some(detail))
        {
            self.failures
                .note(&format!("the briefing was not recorded: {error}"));
        }
    }
}
