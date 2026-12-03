// SPDX-License-Identifier: AGPL-3.0-or-later

//! One run of a new-temp schedule (0034/FR-002 to FR-005): the last-temp
//! check, the hold, the create of a member temp under the parent's team, the
//! start of its CLI, and the record of the temp on the run and the schedule.

use std::path::Path;

use agent_application::common::actor_scope::ActorScope;
use hierarchy_domain::AgentAction;
use kernel::{Actor, AgentId};
use schedule_application::common::models::RunId;
use schedule_domain::{LastTemp, Schedule, TempTemplate};
use serde_json::{Value, json};
use wire::{Request, Response};

use super::ScheduleBridge;
use super::schedule_run_job::Ended;
use crate::server::Ran;

const PREVIOUS_TEMP_EXISTS: &str = "previous temp still exists";
const PARENT_GONE: &str = "the parent no longer exists";
const SERVER_STOPPING: &str = "the server is stopping and starts no agent";
const CLI_DID_NOT_START: &str = "the CLI did not start";
const CREATE_REQUEST: &str = "agent.create";
const MEMBER_ROLE: &str = "member";
/// The id of a request that the server makes itself; no client matches it.
const OWN_REQUEST_ID: u32 = 0;

impl ScheduleBridge {
    /// The run of a new-temp schedule: the last temp, the hold, the create,
    /// and the start. The result is `submitted` once the temp exists and its
    /// CLI started.
    pub(super) async fn run_new_temp(
        &self,
        schedule: &Schedule,
        template: &TempTemplate,
        run: RunId,
    ) -> Ended {
        let (id, owned) = (schedule.id, template.clone());
        let checked = self
            .blocking(move |bridge| bridge.check_before_create(id, &owned))
            .await
            .unwrap_or_else(|message| Some(Ended::failed(message)));
        if let Some(ended) = checked {
            return ended;
        }
        if self.parts.resume.agents.wait_for_sweep().await.is_err() {
            return Ended::failed(SERVER_STOPPING);
        }
        let (owned_schedule, owned) = (schedule.clone(), template.clone());
        let made = self
            .blocking(move |bridge| bridge.create_and_start(&owned_schedule, &owned, run))
            .await
            .unwrap_or_else(|message| Err(Ended::failed(message)));
        let temp = match made {
            Ok(temp) => temp,
            Err(ended) => return ended,
        };
        // The objective takes the queue of the schedule's own directives, so
        // the run settles from what the queue does with it (FR-002).
        Ended {
            temp: Some(temp.clone()),
            ..self.queue(schedule, run, temp.id).await
        }
    }

    /// What can end the run before a temp is made: the previous temp, a hold,
    /// a folder or a parent that is gone. `None` lets the run go on.
    fn check_before_create(
        &self,
        schedule_id: kernel::ScheduleId,
        template: &TempTemplate,
    ) -> Option<Ended> {
        if let Some(existing) = self.previous_temp_still_exists(schedule_id) {
            return Some(Ended::skipped(existing));
        }
        if let Some(ended) = self.held(template.parent) {
            return Some(ended);
        }
        if matches!(self.parts.agents.find(template.parent), Ok(None)) {
            return Some(Ended::failed(PARENT_GONE));
        }
        let folder = Path::new(&template.working_folder);
        (!folder.is_dir()).then(|| {
            Ended::failed(format!(
                "the working folder \"{}\" is not a folder that exists",
                template.working_folder
            ))
        })
    }

    /// The reason to skip when the schedule's last temp has not ended,
    /// whatever its status (0034/FR-003, A4). Read fresh: the schedule of the
    /// round may be older than the last run.
    fn previous_temp_still_exists(&self, schedule_id: kernel::ScheduleId) -> Option<String> {
        let last = self
            .parts
            .store
            .get(schedule_id)
            .ok()
            .flatten()?
            .last_temp?;
        let agent = self.parts.agents.find(last.id).ok().flatten()?;
        Some(format!(
            "{PREVIOUS_TEMP_EXISTS}: {} ({})",
            last.name, agent.status
        ))
    }

    /// The hold check of a schedule-made create: it counts toward no rate
    /// limit and no automatic hold, so only a hold can refuse it.
    fn held(&self, parent: AgentId) -> Option<Ended> {
        let rows = match self.parts.tree.store_snapshot() {
            Ok(rows) => rows,
            Err(error) => {
                return Some(Ended::failed(format!(
                    "the hold check cannot read the tree: {error}"
                )));
            }
        };
        let guarded = self
            .parts
            .holds
            .guard_scheduled(AgentAction::Create, parent, &rows);
        guarded
            .err()
            .map(|refusal| Ended::refused_by_hold(refusal.reason))
    }

    /// The create and the start as the schedule, through the gateway that
    /// the person's create uses, so the worktree, the cap, the placement under
    /// the parent's team, and the start are the same code. The hold is
    /// checked again right before the create. A temp whose CLI did not start
    /// stays for the temp watcher to end, as it ends any temp that failed
    /// (0020/FR-005).
    fn create_and_start(
        &self,
        schedule: &Schedule,
        template: &TempTemplate,
        run: RunId,
    ) -> Result<LastTemp, Ended> {
        if let Some(ended) = self.held(template.parent) {
            return Err(ended);
        }
        let _scope = ActorScope::enter_labeled(Actor::Schedule(schedule.id), &*schedule.name);
        let request = self.create_request(schedule, template);
        let Ran { response, start } = self.parts.resume.agents.run_detailed(&request);
        let temp = created_temp(&response).map_err(Ended::failed)?;
        self.keep_temp(schedule, run, &temp);
        match start.as_ref().and_then(failed_start) {
            Some(reason) => Err(Ended {
                temp: Some(temp),
                ..Ended::failed(reason)
            }),
            None => Ok(temp),
        }
    }

    /// The `agent.create` of a member temp under the parent. The name is the
    /// schedule's; the create numbers it (0034 D6). An own worktree is asked
    /// for only where the folder is inside a git repository, so a folder
    /// outside one gives a temp without it and no failure (FR-005).
    fn create_request(&self, schedule: &Schedule, template: &TempTemplate) -> Request {
        let own_worktree = template.own_worktree && self.is_in_repository(schedule, template);
        let body = json!({
            "name": schedule.name,
            "command": template.cli_command,
            "working_folder": template.working_folder,
            "temp": true,
            "objective": schedule.text,
            "own_worktree": own_worktree,
            "role": {"kind": MEMBER_ROLE, "parent_agent_id": template.parent.to_string()},
        });
        let fields = body.as_object().cloned().unwrap_or_default();
        Request {
            id: OWN_REQUEST_ID,
            kind: CREATE_REQUEST.to_owned(),
            fields,
        }
    }

    /// Whether the folder lies inside a git repository. A folder that cannot
    /// be read counts as inside, so the create reports its own failure.
    fn is_in_repository(&self, schedule: &Schedule, template: &TempTemplate) -> bool {
        match self
            .parts
            .worktrees
            .info(Path::new(&template.working_folder), &schedule.name)
        {
            Ok(None) => false,
            Ok(Some(_)) | Err(_) => true,
        }
    }

    /// Keeps the temp on the run's history row and on the schedule, so the
    /// next run finds it. A failed write is logged; the run still ends.
    fn keep_temp(&self, schedule: &Schedule, run: RunId, temp: &LastTemp) {
        if let Err(error) = self.book.note_temp(run, temp) {
            self.report_storage(&error);
        }
        let _locked = self.lock_schedules();
        let Ok(Some(mut current)) = self.parts.store.get(schedule.id) else {
            return;
        };
        current.last_temp = Some(temp.clone());
        if let Err(error) = self.parts.store.save(&current, self.parts.cap.cap()) {
            self.report_storage(&error);
        }
    }
}

/// The temp that a create answered with, or the create's own refusal.
fn created_temp(response: &Response) -> Result<LastTemp, String> {
    match response {
        Response::Failure { message, .. } => Err(message.clone()),
        Response::Success { result, .. } => {
            let id = result
                .get("id")
                .and_then(Value::as_str)
                .and_then(AgentId::from_uuid_text);
            let name = result.get("name").and_then(Value::as_str);
            id.zip(name)
                .map(|(id, name)| LastTemp {
                    id,
                    name: name.to_owned(),
                })
                .ok_or_else(|| "the create answered without a temp".to_owned())
        }
    }
}

/// Why the CLI of the new temp did not start, from the answer of its start:
/// a session that ended at once carries its exit result.
fn failed_start(answer: &Response) -> Option<String> {
    match answer {
        Response::Failure { message, .. } => Some(message.clone()),
        Response::Success { result, .. } => result
            .get("exit_result")
            .and_then(Value::as_str)
            .map(|exit| format!("{CLI_DID_NOT_START}: {exit}")),
    }
}

#[cfg(test)]
#[path = "temp_run_job.tests.rs"]
mod tests;
