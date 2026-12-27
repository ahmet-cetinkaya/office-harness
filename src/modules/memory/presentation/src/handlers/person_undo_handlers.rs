// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{TextRedactor, Timestamp};
use memory_application::services::{UndoAgent, UndoFault, UndoTarget};
use memory_domain::{Author, UndoPlan};
use serde_json::{Value, json};
use wire::{ErrorCode, Request, Response};

use super::person_refusal::PersonRefusal;
use super::{ChangeHandled, KeptChange, PersonAction};
use crate::contracts::{UndoPreviewFields, UndoRunFields};
use crate::mappings::preview_json;

const PREVIEW: &str = "memory.undo.preview";
const RUN: &str = "memory.undo.run";
const PLAN_CHANGED: &str = "the memory changed after the list was made";

/// True for a request about taking back the writes of an agent.
#[must_use]
pub fn is_undo(kind: &str) -> bool {
    matches!(kind, PREVIEW | RUN)
}

/// Lists and takes back what one agent wrote (0101/FR-004).
pub struct PersonUndoHandlers {
    undo: UndoAgent,
}

impl PersonUndoHandlers {
    #[must_use]
    pub fn new(undo: UndoAgent) -> Self {
        Self { undo }
    }

    #[must_use]
    pub fn handle(
        &self,
        request: &Request,
        redactor: &dyn TextRedactor,
        at: Timestamp,
    ) -> ChangeHandled {
        let answered = if request.kind == RUN {
            self.run(request, redactor, at)
        } else {
            self.preview(request, redactor)
                .map(|preview| (Response::success(request.id, preview), None))
        };
        match answered {
            Ok((response, kept)) => ChangeHandled {
                response,
                kept,
                storage_failure: None,
            },
            Err(refusal) => ChangeHandled {
                response: refusal.answer_to(request.id),
                kept: None,
                storage_failure: refusal.storage_failure(),
            },
        }
    }

    fn preview(
        &self,
        request: &Request,
        redactor: &dyn TextRedactor,
    ) -> Result<Value, PersonRefusal> {
        let fields = UndoPreviewFields::read(&request.fields)?;
        let writers = self.undo.writers(&fields.scope)?;
        let plan = match &fields.target {
            Some(target) => self.undo.plan(target, redactor)?,
            None => UndoPlan::default(),
        };
        Ok(preview_json(&writers, &plan, redactor))
    }

    fn run(
        &self,
        request: &Request,
        redactor: &dyn TextRedactor,
        at: Timestamp,
    ) -> Result<(Response, Option<KeptChange>), PersonRefusal> {
        let UndoRunFields { target, plan_id } = UndoRunFields::read(&request.fields)?;
        let writers = self.undo.writers(&target.scope)?;
        match self.undo.run(&target, &plan_id, redactor, at) {
            Ok(plan) => {
                let answer = json!({
                    "archived": plan.archived.len(),
                    "reverted": plan.reverted.len(),
                    "rejected": plan.rejected.len(),
                });
                let kept = kept_change(target, &writers, &plan);
                Ok((Response::success(request.id, answer), Some(kept)))
            }
            Err(UndoFault::PlanChanged(plan)) => {
                let fields = json!({"preview": preview_json(&writers, &plan, redactor)});
                let response = Response::failure_with_fields(
                    request.id,
                    ErrorCode::Conflict,
                    PLAN_CHANGED,
                    Some(fields),
                );
                Ok((response, None))
            }
            Err(UndoFault::Memory(error)) => Err(error.into()),
        }
    }
}

fn kept_change(target: UndoTarget, writers: &[Author], plan: &UndoPlan) -> KeptChange {
    let name = writers
        .iter()
        .find(|writer| writer.is_agent(&target.agent_id))
        .map_or("", |writer| writer.name.as_str());
    KeptChange {
        action: PersonAction::Undone,
        title: format!(
            "{name}, {} archived, {} reverted, {} rejected",
            plan.archived.len(),
            plan.reverted.len(),
            plan.rejected.len(),
        ),
        scope: target.scope,
    }
}
