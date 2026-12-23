// SPDX-License-Identifier: AGPL-3.0-or-later

//! The model lists that the programs gave, in memory only and until the
//! server ends (0103/FR-006). One run answers everybody who asks for the
//! same list at the same time.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use kernel::{AgentId, Timestamp};

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AdditionsStore, AgentStore, Clock, ModelListRunner};
use crate::common::lookup::require_agent;
use crate::common::models::{ListedModel, ModelListFailure, ModelListProgram};
use crate::common::sign_in_checker::environment_pairs;

/// How old a list may be and still answer an opened list.
const FRESH_FOR_MILLIS: i64 = 5 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadModelList {
    pub models: Vec<ListedModel>,
    pub read_at: Timestamp,
}

/// The newest known list, and why the last run gave none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelListAnswer {
    pub list: Option<ReadModelList>,
    pub failure: Option<ModelListFailure>,
}

/// A keyed hash of variables, so that their values, which can be secrets, do
/// not stay in memory after the run.
type VariablesHash = [u64; 2];

/// Lists are kept apart by the variables, because another key or provider
/// can give other models.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ListKey {
    program: ModelListProgram,
    variables: VariablesHash,
}

#[derive(Debug, Default)]
struct KnownList {
    list: Option<ReadModelList>,
    is_running: bool,
    /// How many runs ended, so that one who waits sees the end of its run.
    ended_runs: u64,
    last_failure: Option<ModelListFailure>,
}

#[derive(Clone)]
pub struct ModelLists {
    agents: Arc<dyn AgentStore>,
    additions: Arc<dyn AdditionsStore>,
    runner: Arc<dyn ModelListRunner>,
    clock: Arc<dyn Clock>,
    known: Arc<KnownLists>,
}

#[derive(Default)]
struct KnownLists {
    lists: Mutex<HashMap<ListKey, KnownList>>,
    run_ended: Condvar,
    /// Two random keys of this server run. One 64-bit hash alone could, very
    /// rarely, give one agent the list of another environment.
    hash_keys: [RandomState; 2],
}

impl ModelLists {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        additions: Arc<dyn AdditionsStore>,
        runner: Arc<dyn ModelListRunner>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            agents,
            additions,
            runner,
            clock,
            known: Arc::default(),
        }
    }

    /// The models of `program`: a fresh list, or the answer of a new run,
    /// which `is_refresh` always asks for. With `agent_id`, the program gets
    /// the saved variables of that agent.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, and the errors of the stores. A
    /// program that gives no list is an answer, not an error.
    pub fn ask(
        &self,
        program: ModelListProgram,
        agent_id: Option<AgentId>,
        is_refresh: bool,
    ) -> Result<ModelListAnswer, ApplicationError> {
        let variables = self.variables_of(agent_id)?;
        let key = ListKey {
            program,
            variables: self.known.hash_of(&variables),
        };
        let mut lists = self.lists();
        let known = lists.entry(key.clone()).or_default();
        if known.is_running {
            let awaited = known.ended_runs + 1;
            return Ok(self.answer_of_run(lists, &key, awaited));
        }
        if let Some(list) = known.list.as_ref().filter(|_| !is_refresh)
            && self.is_fresh(list)
        {
            return Ok(ModelListAnswer {
                list: Some(list.clone()),
                failure: None,
            });
        }
        known.is_running = true;
        drop(lists);
        Ok(self.run(&key, &variables))
    }

    fn variables_of(
        &self,
        agent_id: Option<AgentId>,
    ) -> Result<Vec<(String, String)>, ApplicationError> {
        let Some(agent_id) = agent_id else {
            return Ok(Vec::new());
        };
        require_agent(&*self.agents, agent_id)?;
        let saved = self.additions.load(agent_id)?;
        let mut variables =
            saved.map_or_else(Vec::new, |record| environment_pairs(&record.additions));
        variables.sort();
        Ok(variables)
    }

    fn is_fresh(&self, list: &ReadModelList) -> bool {
        let age = self.clock.now().as_unix_millis() - list.read_at.as_unix_millis();
        // A clock that was set back makes a list look new forever.
        (0..=FRESH_FOR_MILLIS).contains(&age)
    }

    /// Runs the list command without the lock, so another list is not held up.
    fn run(&self, key: &ListKey, variables: &[(String, String)]) -> ModelListAnswer {
        let running = RunningList {
            known: &self.known,
            key,
            outcome: Err(ModelListFailure::EndedWithError),
        };
        let outcome = self
            .runner
            .run(key.program, variables)
            .map(|models| ReadModelList {
                models,
                read_at: self.clock.now(),
            });
        running.end(outcome)
    }

    fn answer_of_run(
        &self,
        lists: MutexGuard<'_, HashMap<ListKey, KnownList>>,
        key: &ListKey,
        awaited: u64,
    ) -> ModelListAnswer {
        let lists = self
            .known
            .run_ended
            .wait_while(lists, |lists| {
                lists
                    .get(key)
                    .is_some_and(|known| known.ended_runs < awaited)
            })
            .unwrap_or_else(PoisonError::into_inner);
        lists
            .get(key)
            .map_or_else(ModelListAnswer::default, KnownList::answer)
    }

    fn lists(&self) -> MutexGuard<'_, HashMap<ListKey, KnownList>> {
        self.known.lock()
    }
}

impl KnownLists {
    fn lock(&self) -> MutexGuard<'_, HashMap<ListKey, KnownList>> {
        self.lists.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn hash_of(&self, variables: &[(String, String)]) -> VariablesHash {
        self.hash_keys.each_ref().map(|key| key.hash_one(variables))
    }
}

impl KnownList {
    fn answer(&self) -> ModelListAnswer {
        ModelListAnswer {
            list: self.list.clone(),
            failure: self.last_failure,
        }
    }
}

/// A run that is going on. Its drop ends it for everybody who waits, also
/// when the runner panics.
struct RunningList<'a> {
    known: &'a KnownLists,
    key: &'a ListKey,
    outcome: Result<ReadModelList, ModelListFailure>,
}

impl RunningList<'_> {
    fn end(mut self, outcome: Result<ReadModelList, ModelListFailure>) -> ModelListAnswer {
        self.outcome = outcome;
        let (known, key) = (self.known, self.key);
        drop(self);
        known
            .lock()
            .get(key)
            .map_or_else(ModelListAnswer::default, KnownList::answer)
    }
}

impl Drop for RunningList<'_> {
    fn drop(&mut self) {
        if let Some(known) = self.known.lock().get_mut(self.key) {
            known.is_running = false;
            known.ended_runs += 1;
            known.last_failure = self.outcome.as_ref().err().copied();
            if let Ok(list) = &self.outcome {
                known.list = Some(list.clone());
            }
        }
        self.known.run_ended.notify_all();
    }
}

#[cfg(test)]
#[path = "model_lists.tests.rs"]
mod tests;
