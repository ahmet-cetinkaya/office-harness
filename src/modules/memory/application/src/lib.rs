// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory module use cases: search, read, and save the entries of a
//! project or a team. The store
//! is a port; the host decides the reach of a caller and passes in the one
//! lock that makes every change run one at a time.

pub mod common;
pub mod services;
