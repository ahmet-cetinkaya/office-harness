// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the office sends to a model program and takes from it (0120): plain
//! HTTP to an address that it checked at that connection, without a proxy and
//! without a redirect. An answer is data only.

mod answers;
mod connection;
mod model_program_client;

pub use connection::{ProgramFault, Resolver, system_resolver};
pub use model_program_client::{ModelProgramClient, VectorRequest};
