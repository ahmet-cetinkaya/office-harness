// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_presentation::Requester;
use kernel::AgentId;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::unreadable;
use super::board_requests::Answered;
use super::server_state::ServerState;

const ATTACHMENT_ADD: &str = "board.attachment.add";
const NO_WORKING_FOLDER: &str = "the agent row records no working folder";

/// Answers `board.attachment.add` and `board.attachment.get` of an agent
/// (0090/D13). Both work in the working folder that the agent's row records,
/// and nowhere else. A request that cannot start answers with a reason and
/// keeps nothing, so its rate slot goes back.
pub(super) async fn answer_attachment_change(
    state: &ServerState,
    caller: AgentId,
    request: Request,
    requester: Requester,
) -> Answered {
    let guard = state.archive_guard.clone();
    let folder = spawn_blocking(move || guard.working_folder_of(caller))
        .await
        .map_err(|error| error.to_string())
        .and_then(|read| read);
    let folder = match folder {
        Ok(Some(folder)) => folder,
        Ok(None) => return refused(&request, NO_WORKING_FOLDER),
        Err(error) => return failed(state, caller, &request, &error),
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

fn refused(request: &Request, reason: &str) -> Answered {
    Answered {
        response: Response::failure(request.id, ErrorCode::Refused, reason),
        kept: false,
    }
}

fn failed(state: &ServerState, caller: AgentId, request: &Request, error: &str) -> Answered {
    Answered {
        response: unreadable(state, caller, request, error),
        kept: false,
    }
}
