// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use kernel::{AgentId, Timestamp};

use crate::errors::AgentError;
use crate::value_objects::{TaskDeliveryId, TaskSessionId};

/// One accepted task directive on its way into a task session (0052 D13): it
/// ends when the task is submitted or the directive is withdrawn, and one
/// that a server end without a normal stop left open is cut off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDelivery {
    pub id: TaskDeliveryId,
    pub task_id: String,
    pub sender_id: AgentId,
    pub target_id: AgentId,
    /// `None` until the task session is open.
    pub task_session_id: Option<TaskSessionId>,
    pub accepted_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub end_reason: Option<DeliveryEnd>,
}

/// Why a task delivery ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryEnd {
    Submitted,
    Withdrawn,
    CutOff,
}

const SUBMITTED: &str = "submitted";
const WITHDRAWN: &str = "withdrawn";
const CUT_OFF: &str = "cut_off";

impl fmt::Display for DeliveryEnd {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Submitted => SUBMITTED,
            Self::Withdrawn => WITHDRAWN,
            Self::CutOff => CUT_OFF,
        })
    }
}

impl FromStr for DeliveryEnd {
    type Err = AgentError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            SUBMITTED => Ok(Self::Submitted),
            WITHDRAWN => Ok(Self::Withdrawn),
            CUT_OFF => Ok(Self::CutOff),
            other => Err(AgentError::UnknownDeliveryEnd(other.to_owned())),
        }
    }
}

#[cfg(test)]
#[path = "task_delivery.tests.rs"]
mod tests;
