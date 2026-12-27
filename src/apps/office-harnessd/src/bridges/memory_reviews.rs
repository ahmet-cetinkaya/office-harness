// SPDX-License-Identifier: AGPL-3.0-or-later

//! The reviews of the memories (0101/FR-009): the person picks an agent, the
//! office puts one request into its queue, and the review ends with the report
//! of the agent, by the person, or when the agent cannot go on.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use agent_application::common::interfaces::AgentStore;
use agent_application::common::models::AgentAction;
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::{
    QueuedAnswer, SendDirectiveHandler, WaitingDirective,
};
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_application::common::interfaces::TreeSnapshot;
use hierarchy_application::common::ports::PersonMessageOutcomes;
use hierarchy_domain::EntryId;
use kernel::{Actor, AgentId, Timestamp};
use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::{Review, ReviewRequest, ReviewScopes, Reviewer};
use memory_domain::{MemoryId, Scope};
use memory_presentation::{ReviewCandidate, ReviewHost, ReviewRefusal, review_request_text};

use super::directive_bridges::DirectiveJournalBridge;
use super::{
    AnswerWake, MemoryNews, MemoryReach, ScheduleTime, SleepingAgents, StatusOrder, WakeBook,
};
use crate::bootstrap::ServerLog;

/// A review that nobody ended ends by itself after this time.
const REVIEW_LIMIT_MS: i64 = 24 * 60 * 60 * 1_000;
const REVIEW_OF: &str = "review of the memory of";
/// The key of a request that is the directive of a schedule run starts with
/// this; any other key is the id of its entry.
const RUN_KEY_PREFIX: &str = "run:";
const NOT_READY: &str = "the server is not ready";
const COULD_NOT_KEEP: &str = "the office could not keep the request";

/// Why a review ended, as the action record says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewEnd {
    Reported,
    ByThePerson,
    AgentStopped,
    AgentGone,
    ReachLost,
    RequestNotGiven,
    TooLong,
}

impl ReviewEnd {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Reported => "the agent reported that it is done",
            Self::ByThePerson => "the person ended it",
            Self::AgentStopped => "the agent stopped",
            Self::AgentGone => "the agent was archived or deleted",
            Self::ReachLost => "the agent can no longer read this memory",
            Self::RequestNotGiven => "the agent did not get the request",
            Self::TooLong => "24 hours passed",
        }
    }
}

/// What a start of a review needs besides the memory.
pub struct ReviewServices {
    pub handler: Arc<SendDirectiveHandler>,
    pub agents: Arc<dyn AgentStore>,
    pub status_order: StatusOrder,
    pub sleeping: SleepingAgents,
    pub wakes: WakeBook,
    pub wake: AnswerWake,
    pub journal: DirectiveJournalBridge,
    pub time: &'static dyn ScheduleTime,
}

/// The queue is built before the services that a review joins, so they connect
/// last.
pub struct MemoryReviews {
    reviews: ReviewScopes,
    reach: Arc<MemoryReach>,
    news: MemoryNews,
    log: ServerLog,
    services: OnceLock<ReviewServices>,
    /// Held from the push of a request until its review keeps the entry, so
    /// that the end of its typing finds the review. A holder waits for the
    /// lock of the queue and that of the memory only.
    requests: Mutex<()>,
}

impl MemoryReviews {
    #[must_use]
    pub fn new(
        reviews: ReviewScopes,
        reach: Arc<MemoryReach>,
        news: MemoryNews,
        log: ServerLog,
    ) -> Self {
        Self {
            reviews,
            reach,
            news,
            log,
            services: OnceLock::new(),
            requests: Mutex::default(),
        }
    }

    pub fn connect(&self, services: ReviewServices) {
        // The server connects once; a second call has nothing to change.
        let _ = self.services.set(services);
    }

    /// Opens the review of a weekly run, whose directive is its request
    /// (0101/FR-010).
    ///
    /// # Errors
    /// Why no review starts, for the history of the schedule.
    pub fn open_for_run(&self, scope: &Scope, agent_id: AgentId, run: i64) -> Result<(), String> {
        let services = self.services.get().ok_or(NOT_READY)?;
        let tree = self.reach.tree_now()?;
        let caller = self.reach.caller(agent_id, &tree)?;
        if !caller.place.reaches(scope) {
            return Err(ReviewEnd::ReachLost.as_str().to_owned());
        }
        let reviewer = Reviewer {
            agent_id: agent_id.to_string(),
            name: caller.author.name,
        };
        let id = self
            .reviews
            .open(scope.clone(), reviewer, services.time.now())
            .map_err(|error| error.to_string())?;
        self.reviews.request_waits(id, run_key(run));
        self.news.changed(scope);
        Ok(())
    }

    /// Whether the review of the run is open and its agent has no request yet.
    #[must_use]
    pub fn waits_for_run(&self, run: i64) -> bool {
        self.waiting_for(&run_key(run)).is_some()
    }

    /// The agent got the directive of the run.
    pub fn run_given(&self, run: i64) {
        self.reviews.request_given(&run_key(run));
    }

    /// The agent did not get the directive of the run. The history of the
    /// schedule says why, so the action record stays quiet.
    pub fn run_failed(&self, run: i64) {
        let ended = self
            .waiting_for(&run_key(run))
            .and_then(|review| self.reviews.end(review.id));
        if let Some(review) = ended {
            self.news.changed(&review.scope);
        }
    }

    /// The agent sent a `done` report. One that did not get the request yet
    /// reports something else.
    pub fn reported(&self, agent_id: AgentId) {
        let agent_id = agent_id.to_string();
        for review in self.reviews.all() {
            if review.agent_id == agent_id && review.request == ReviewRequest::Given {
                self.end_with(review.id, ReviewEnd::Reported);
            }
        }
    }

    /// The session of the agent ended.
    pub fn agent_stopped(&self, agent_id: &str) {
        for review in self.reviews.all() {
            if review.agent_id == agent_id && !self.is_waking(&review) {
                self.end_with(review.id, ReviewEnd::AgentStopped);
            }
        }
    }

    /// Ends the reviews that cannot go on.
    pub fn look_at_open_ones(&self) {
        let reviews = self.reviews.all();
        let Some(services) = self.services.get().filter(|_| !reviews.is_empty()) else {
            return;
        };
        let now = services.time.now();
        let tree = match self.reach.tree_now() {
            Ok(tree) => tree,
            Err(error) => return self.report(&error),
        };
        for review in reviews {
            match self.end_of(services, &review, &tree, now) {
                Ok(Some(end)) => self.end_with(review.id, end),
                Ok(None) => {}
                Err(error) => self.report(&error),
            }
        }
    }

    fn end_of(
        &self,
        services: &ReviewServices,
        review: &Review,
        tree: &TreeSnapshot,
        now: Timestamp,
    ) -> Result<Option<ReviewEnd>, String> {
        if now.as_unix_millis() - review.started_at.as_unix_millis() >= REVIEW_LIMIT_MS {
            return Ok(Some(ReviewEnd::TooLong));
        }
        let id = agent_id_of(review)?;
        let agent = services
            .agents
            .find(id)
            .map_err(|error| error.to_string())?
            .filter(|agent| !agent.is_archived());
        let Some(agent) = agent else {
            return Ok(Some(ReviewEnd::AgentGone));
        };
        if !can_take_a_request(&agent) && !self.is_waking(review) {
            return Ok(Some(ReviewEnd::AgentStopped));
        }
        let is_in_reach = self.reach.caller(id, tree)?.place.reaches(&review.scope);
        Ok((!is_in_reach).then_some(ReviewEnd::ReachLost))
    }

    /// A wake that cannot continue the session starts a new one, and the
    /// agent is not running between the two.
    fn is_waking(&self, review: &Review) -> bool {
        let (Some(services), Ok(agent_id)) = (self.services.get(), agent_id_of(review)) else {
            return false;
        };
        services.wakes.stage(agent_id).is_some()
    }

    /// Ends the review once, takes its request back when it still waits, and
    /// tells the windows. The caller holds no lock of the queue or the memory.
    fn end_with(&self, id: MemoryId, end: ReviewEnd) {
        let Some(review) = self.reviews.end(id) else {
            return;
        };
        if let (Some(services), Ok(agent_id)) = (self.services.get(), agent_id_of(&review)) {
            // An entry that left the queue is gone, and the queue still holds
            // a lock while it says so.
            if end != ReviewEnd::RequestNotGiven {
                take_back_request(&services.handler, agent_id, &review, end);
            }
            if end != ReviewEnd::AgentGone {
                self.record(agent_id, &review.scope, Some(end));
            }
        }
        self.news.changed(&review.scope);
    }

    /// The request left the queue and the agent did not get it.
    fn request_failed(&self, entry: &WaitingDirective) {
        let key = {
            let _turn = self.requests.lock().unwrap_or_else(PoisonError::into_inner);
            entry.entry_id.as_uuid_text()
        };
        if let Some(review) = self.waiting_for(&key) {
            self.end_with(review.id, ReviewEnd::RequestNotGiven);
        }
    }

    /// The review whose request has this key and still waits.
    fn waiting_for(&self, key: &str) -> Option<Review> {
        self.reviews
            .all()
            .into_iter()
            .find(|review| matches!(&review.request, ReviewRequest::Waiting(own) if own == key))
    }

    fn record(&self, agent_id: AgentId, scope: &Scope, end: Option<ReviewEnd>) {
        let Some(services) = self.services.get() else {
            return;
        };
        let name = self.reach.recorded_name(scope).ok().flatten();
        let name = name.as_deref().unwrap_or(&scope.id);
        let mut detail = format!("{REVIEW_OF} {} {name}", scope.kind.as_str());
        if let Some(end) = end {
            detail.push_str(" ended: ");
            detail.push_str(end.as_str());
        }
        let actor = match end {
            None | Some(ReviewEnd::ByThePerson) => Actor::User,
            Some(_) => Actor::Office,
        };
        services.journal.record_as(
            actor,
            None,
            agent_id,
            AgentAction::Directive,
            None,
            Some(&detail),
        );
    }

    /// The agent, when it can review the scope now.
    fn reviewer(
        &self,
        services: &ReviewServices,
        scope: &Scope,
        agent_id: &str,
    ) -> Result<Agent, ReviewRefusal> {
        let cannot = || ReviewRefusal::AgentCannotReview;
        let id: AgentId = agent_id.parse().map_err(|_| cannot())?;
        let agent = services
            .agents
            .find(id)
            .map_err(|error| self.unreadable(&error.to_string()))?
            .filter(|agent| agent.temp.is_none() && can_take_a_request(agent))
            .ok_or_else(cannot)?;
        let tree = self
            .reach
            .tree_now()
            .map_err(|error| self.unreadable(&error))?;
        let caller = self
            .reach
            .caller(id, &tree)
            .map_err(|error| self.unreadable(&error))?;
        if caller.place.reaches(scope) {
            Ok(agent)
        } else {
            Err(cannot())
        }
    }

    /// Opens the review and queues its request; a request that the queue
    /// refuses leaves no review.
    fn open_with_request(
        &self,
        services: &ReviewServices,
        scope: &Scope,
        agent: &Agent,
    ) -> Result<(MemoryId, EntryId), ReviewRefusal> {
        let reviewer = Reviewer {
            agent_id: agent.id.to_string(),
            name: agent.name.to_string(),
        };
        let _turn = self.requests.lock().unwrap_or_else(PoisonError::into_inner);
        let id = self
            .reviews
            .open(scope.clone(), reviewer, services.time.now())
            .map_err(ReviewRefusal::Memory)?;
        let text = review_request_text(scope);
        match services.handler.queue_review_request(agent.id, &text) {
            Ok(QueuedAnswer { entry, .. }) => {
                self.reviews
                    .request_waits(id, entry.entry_id.as_uuid_text());
                Ok((id, entry.entry_id))
            }
            Err(error) => {
                let _ = self.reviews.end(id);
                Err(self.not_queued(error))
            }
        }
    }

    fn not_queued(&self, error: HierarchyApplicationError) -> ReviewRefusal {
        match error {
            HierarchyApplicationError::Refused(reason) => ReviewRefusal::NotQueued(reason),
            error => {
                self.log.error(&format!(
                    "a request to review a memory was not kept: {error}"
                ));
                ReviewRefusal::NotQueued(COULD_NOT_KEEP.to_owned())
            }
        }
    }

    fn unreadable(&self, error: &str) -> ReviewRefusal {
        self.report(error);
        ReviewRefusal::Unreadable
    }

    fn report(&self, error: &str) {
        self.log
            .error(&format!("a review of a memory cannot be checked: {error}"));
    }
}

impl ReviewHost for MemoryReviews {
    fn candidates(&self, scope: &Scope) -> Result<Option<Vec<ReviewCandidate>>, ReviewRefusal> {
        let unreadable = |error: String| self.unreadable(&error);
        let Some(services) = self.services.get() else {
            return Ok(None);
        };
        if self.reach.scope_name(scope).map_err(unreadable)?.is_none() {
            return Ok(None);
        }
        let agents = services
            .agents
            .list()
            .map_err(|error| self.unreadable(&error.to_string()))?;
        let tree = self.reach.tree_now().map_err(unreadable)?;
        let mut candidates = Vec::new();
        for agent in agents {
            let is_free = agent.temp.is_none() && can_take_a_request(&agent);
            if !is_free {
                continue;
            }
            let caller = self.reach.caller(agent.id, &tree).map_err(unreadable)?;
            if caller.place.reaches(scope) {
                candidates.push(ReviewCandidate {
                    agent_id: agent.id.to_string(),
                    name: agent.name.to_string(),
                    status: agent.status.as_str(),
                });
            }
        }
        Ok(Some(candidates))
    }

    fn start(&self, scope: Scope, agent_id: &str) -> Result<MemoryId, ReviewRefusal> {
        let services = self.services.get().ok_or(ReviewRefusal::Unreadable)?;
        let name = self
            .reach
            .scope_name(&scope)
            .map_err(|error| self.unreadable(&error))?;
        if name.is_none() {
            return Err(ReviewRefusal::Memory(MemoryApplicationError::NotFound));
        }
        let (id, agent_id, asleep_entry) = {
            // No stop and no archive of the agent comes between the check and
            // the queue.
            let _status = services
                .status_order
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let agent = self.reviewer(services, &scope, agent_id)?;
            let (id, entry_id) = self.open_with_request(services, &scope, &agent)?;
            let is_asleep =
                agent.status == AgentStatus::Asleep || services.sleeping.contains(agent.id);
            (id, agent.id, is_asleep.then_some(entry_id))
        };
        self.record(agent_id, &scope, None);
        if let Some(entry_id) = asleep_entry {
            services.wake.start(agent_id, entry_id);
        }
        self.news.changed(&scope);
        Ok(id)
    }

    fn end(&self, id: MemoryId) {
        self.end_with(id, ReviewEnd::ByThePerson);
    }
}

impl PersonMessageOutcomes for MemoryReviews {
    fn submitted(&self, entry: &WaitingDirective) {
        let _turn = self.requests.lock().unwrap_or_else(PoisonError::into_inner);
        self.reviews.request_given(&entry.entry_id.as_uuid_text());
    }

    fn unsubmitted(&self, entry: &WaitingDirective, _reason: &str) {
        self.request_failed(entry);
    }

    fn withdrawn(&self, entry: &WaitingDirective, _reason: &str) {
        self.request_failed(entry);
    }

    /// A start of the server drops the request, so nothing cuts it off.
    fn cut_off(&self, _entry: &WaitingDirective) {}
}

fn can_take_a_request(agent: &Agent) -> bool {
    agent.status.is_running() || agent.status == AgentStatus::Asleep
}

fn agent_id_of(review: &Review) -> Result<AgentId, String> {
    review
        .agent_id
        .parse()
        .map_err(|_| format!("{} is no id of an agent", review.agent_id))
}

fn run_key(run: i64) -> String {
    format!("{RUN_KEY_PREFIX}{run}")
}

fn take_back_request(
    handler: &SendDirectiveHandler,
    agent_id: AgentId,
    review: &Review,
    end: ReviewEnd,
) {
    let ReviewRequest::Waiting(key) = &review.request else {
        return;
    };
    let run = key.strip_prefix(RUN_KEY_PREFIX);
    if let Some(run) = run.and_then(|run| run.parse().ok()) {
        handler.withdraw_run(agent_id, run, end.as_str());
    } else if let Some(entry_id) = EntryId::from_uuid_text(key) {
        handler.withdraw_review_request(agent_id, entry_id, end.as_str());
    }
}
