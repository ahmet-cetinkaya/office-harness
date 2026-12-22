// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CommentText, mentioned_agent_ids};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::OfficeDirectory;

/// The mentioned ids to keep with a comment: those of agents that exist, and
/// those in `earlier`, which the comment held before an edit, so the mention
/// of an agent that is deleted since stays a mention.
pub(super) fn kept_mentions(
    directory: &dyn OfficeDirectory,
    text: &CommentText,
    earlier: &[String],
) -> Result<Vec<String>, BoardApplicationError> {
    let mentioned = mentioned_agent_ids(text.as_str());
    if mentioned.is_empty() {
        return Ok(Vec::new());
    }
    let agents = directory.live_agent_ids()?;
    Ok(mentioned
        .into_iter()
        .map(str::to_owned)
        .filter(|id| agents.contains(id) || earlier.contains(id))
        .collect())
}

#[cfg(test)]
#[path = "kept_mentions.tests.rs"]
mod tests;
