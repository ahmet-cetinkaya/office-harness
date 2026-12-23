// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_presentation::Requester;
use kernel::AgentId;
use tokio::task::spawn_blocking;
use wire::Request;

use super::agent_board::unreadable;
use super::board_requests::Answered;
use super::server_state::ServerState;

const ATTACHMENT_ADD: &str = "board.attachment.add";

/// Answers `board.attachment.add` and `board.attachment.get` of an agent
/// (0090/D13). Both work in the folder that the agent works in now, read once
/// for the request, and nowhere else (0105). A request that cannot start
/// answers with a reason and keeps nothing, so its rate slot goes back.
pub(super) async fn answer_attachment_change(
    state: &ServerState,
    caller: AgentId,
    request: Request,
    requester: Requester,
) -> Answered {
    let files = state.agent_files.clone();
    let folder = match spawn_blocking(move || files.root_of(caller)).await {
        Ok(Ok(folder)) => folder,
        Ok(Err(error)) => return failed(state, caller, &request, &error.to_string()),
        Err(error) => return failed(state, caller, &request, &error.to_string()),
    };
    if request.kind == ATTACHMENT_ADD {
        state
            .board
            .add_agent_file(request, requester, folder, Arc::clone(&state.redactor))
            .await
    } else {
        state
            .board
            .copy_agent_attachment(request, requester, folder)
            .await
    }
}

fn failed(state: &ServerState, caller: AgentId, request: &Request, error: &str) -> Answered {
    Answered {
        response: unreadable(state, caller, request, error),
        kept: false,
    }
}
