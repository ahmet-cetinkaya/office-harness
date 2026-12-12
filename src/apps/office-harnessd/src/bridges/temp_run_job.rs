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

    /// The reason to skip when a temp of the schedule has not ended, whatever
    /// its status (0034/FR-003, A4). It fails closed: a read that fails skips
    /// the run with that reason, because a second temp must never start beside
    /// a first one that cannot be seen. Two reads agree: the last temp that the
    /// schedule remembers, and every temp that the schedule created, so a
    /// temp whose record failed to save still blocks the next run.
    fn previous_temp_still_exists(&self, schedule_id: kernel::ScheduleId) -> Option<String> {
        previous_temp_skip(
            self.remembered_temp(schedule_id),
            self.temp_made_by(schedule_id),
        )
    }

    /// The name and status of the schedule's last temp, read fresh: the
    /// schedule of the round may be older than the last run.
    fn remembered_temp(
        &self,
        schedule_id: kernel::ScheduleId,
    ) -> Result<Option<(String, String)>, String> {
        let stored = self
            .parts
            .store
            .get(schedule_id)
            .map_err(|e| e.to_string())?;
        let Some(last) = stored.and_then(|schedule| schedule.last_temp) else {
            return Ok(None);
        };
        let agent = self.parts.agents.find(last.id).map_err(|e| e.to_string())?;
        Ok(agent.map(|agent| (last.name, agent.status.to_string())))
    }

    /// The name and status of a temp that this schedule created and that
    /// still exists.
    fn temp_made_by(
        &self,
        schedule_id: kernel::ScheduleId,
    ) -> Result<Option<(String, String)>, String> {
        let agents = self.parts.agents.list().map_err(|e| e.to_string())?;
        Ok(agents.into_iter().find_map(|agent| {
            let made_here = agent.temp.as_ref().is_some_and(
                |mark| matches!(mark.creator, Actor::Schedule(id) if id == schedule_id),
            );
            made_here.then(|| (agent.name.to_string(), agent.status.to_string()))
        }))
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
    /// the parent's team, and the start are the same code. The maker and the
    /// hold are checked again right before the create. A temp whose CLI did not start
    /// stays for the temp watcher to end, as it ends any temp that failed
    /// (0020/FR-005).
    fn create_and_start(
        &self,
        schedule: &Schedule,
        template: &TempTemplate,
        run: RunId,
    ) -> Result<LastTemp, Ended> {
        if let Some(ended) = self
            .maker_ended(schedule)
            .or_else(|| self.held(template.parent))
        {
            return Err(ended);
        }
        let _scope = ActorScope::enter_schedule(
            Actor::Schedule(schedule.id),
            &*schedule.name,
            schedule.maker.agent_name(),
        );
        let request = self.create_request(schedule, template);
        let Ran {
            response, start, ..
        } = self.parts.resume.agents.run_detailed(&request);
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

    /// Keeps the temp on the run's history row and on the schedule. A failed
    /// write is logged; the next run still finds the temp through the agent
    /// list (`temp_made_by`), so temps cannot stack.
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

/// The skip reason from the two reads of the previous temp. A failed read
/// skips the run, with the failure as the reason.
fn previous_temp_skip(
    remembered: Result<Option<(String, String)>, String>,
    made: Result<Option<(String, String)>, String>,
) -> Option<String> {
    match (remembered, made) {
        (Ok(None), Ok(None)) => None,
        (Ok(Some((name, status))), _) | (_, Ok(Some((name, status)))) => {
            Some(format!("{PREVIOUS_TEMP_EXISTS}: {name} ({status})"))
        }
        (Err(error), _) | (_, Err(error)) => Some(format!(
            "cannot tell whether the previous temp still exists: {error}"
        )),
    }
}
