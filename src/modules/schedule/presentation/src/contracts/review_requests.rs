// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use schedule_domain::{Repeat, ReviewedKind, ReviewedScope};
use serde_json::{Map, Value};

use super::{Fields, ReadError, read_repeat};
use crate::handlers::HandlerError;

pub const AGENT_ID: &str = "agent_id";
const KNOWN_FIELDS: [&str; 4] = ["scope", AGENT_ID, "repeat", "is_on"];

/// `memory.weekly_review.set` (0101).
pub struct WeeklyReviewFields {
    pub scope: ReviewedScope,
    /// `None` turns the weekly review off.
    pub setting: Option<WeeklySetting>,
}

pub struct WeeklySetting {
    pub agent: AgentId,
    pub repeat: Repeat,
}

impl WeeklyReviewFields {
    /// # Errors
    /// The field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, HandlerError> {
        let fields = Fields(body);
        if let Some(name) = body
            .keys()
            .find(|name| !KNOWN_FIELDS.contains(&name.as_str()))
        {
            return Err(HandlerError::invalid(format!(
                "{name} is not a field of this request"
            )));
        }
        let scope = read_scope(
            fields
                .required_object("scope")
                .map_err(HandlerError::invalid)?,
        )?;
        let is_on = fields
            .optional_bool("is_on")
            .map_err(HandlerError::invalid)?;
        if is_on == Some(false) {
            return Ok(Self {
                scope,
                setting: None,
            });
        }
        let agent = fields
            .required_text(AGENT_ID)
            .map_err(HandlerError::invalid)?;
        let agent = agent.parse().map_err(|_| {
            HandlerError::invalid_field(
                AGENT_ID,
                "target_missing",
                "must name an agent that exists",
            )
        })?;
        let repeat = fields
            .required_object("repeat")
            .map_err(HandlerError::invalid)?;
        let repeat = read_repeat(repeat).map_err(|error| match error {
            ReadError::Request(message) => HandlerError::invalid(message),
            ReadError::Rule(error) => HandlerError::invalid_fields(&[error]),
        })?;
        Ok(Self {
            scope,
            setting: Some(WeeklySetting { agent, repeat }),
        })
    }
}

fn read_scope(body: &Map<String, Value>) -> Result<ReviewedScope, HandlerError> {
    let fields = Fields(body);
    let kind = fields
        .required_text("kind")
        .map_err(HandlerError::invalid)?;
    let id = fields.required_text("id").map_err(HandlerError::invalid)?;
    let kind = ReviewedKind::parse(&kind)
        .ok_or_else(|| HandlerError::invalid("the kind of a scope is project or team"))?;
    Ok(ReviewedScope { kind, id })
}
