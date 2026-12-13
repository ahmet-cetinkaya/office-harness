// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use serde_json::Value;
use usage_application::common::errors::UsageApplicationError;
use usage_application::queries::agent_usage::AgentUsageHandler;
use usage_application::queries::list_usage::ListUsageHandler;
use usage_domain::Period;
use wire::{ErrorCode, Request, Response};

use crate::usage_json::{agent_usage_json, usage_list_json};

pub const LIST_REQUEST: &str = "usage.list";
pub const AGENT_REQUEST: &str = "usage.agent";

const PERIOD_FIELD: &str = "period";
const AGENT_ID_FIELD: &str = "agent_id";

/// Answers `usage.list` and `usage.agent`. Both only read.
#[derive(Clone)]
pub struct UsageHandlers {
    list: ListUsageHandler,
    agent: AgentUsageHandler,
}

impl UsageHandlers {
    #[must_use]
    pub fn new(list: ListUsageHandler, agent: AgentUsageHandler) -> Self {
        Self { list, agent }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind == LIST_REQUEST || kind == AGENT_REQUEST
    }

    /// `now` and `zone` come from the host, so the use cases read no clock.
    #[must_use]
    pub fn handle(&self, request: &Request, now: Timestamp, zone: &TimeZone) -> Response {
        let answered = if request.kind == LIST_REQUEST {
            self.answer_list(request, now, zone)
        } else {
            self.answer_agent(request, now, zone)
        };
        match answered {
            Ok(result) => Response::success(request.id, result),
            Err((code, message)) => Response::failure(request.id, code, message),
        }
    }

    fn answer_list(
        &self,
        request: &Request,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Result<Value, (ErrorCode, String)> {
        let period = request
            .fields
            .get(PERIOD_FIELD)
            .and_then(Value::as_str)
            .and_then(Period::from_code)
            .ok_or_else(|| {
                (
                    ErrorCode::Invalid,
                    "period must be hours6, today, days7, or days30".to_owned(),
                )
            })?;
        let list = self
            .list
            .handle(period, now, zone)
            .map_err(|error| internal_failure(&error))?;
        Ok(usage_list_json(&list))
    }

    fn answer_agent(
        &self,
        request: &Request,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Result<Value, (ErrorCode, String)> {
        let agent_id = request
            .fields
            .get(AGENT_ID_FIELD)
            .and_then(Value::as_str)
            .and_then(AgentId::from_uuid_text)
            .ok_or_else(|| (ErrorCode::Invalid, "agent_id is not an agent id".to_owned()))?;
        let usage = self
            .agent
            .handle(agent_id, now, zone)
            .map_err(|error| internal_failure(&error))?;
        Ok(agent_usage_json(&usage))
    }
}

fn internal_failure(error: &UsageApplicationError) -> (ErrorCode, String) {
    (ErrorCode::Internal, error.to_string())
}
