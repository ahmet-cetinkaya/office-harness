// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory module presentation: the requests and the answers of the memory of
//! an agent. The host names the caller from the connection and its place from
//! the tree; nothing in a request says who asks.

mod contracts;
mod handlers;
mod mappings;

pub use handlers::{
    AgentCaller, AgentMemoryHandlers, Handled, KeptWrite, NOT_AN_ORDER, StorageFailure,
    WriteAction, is_read, is_write,
};
