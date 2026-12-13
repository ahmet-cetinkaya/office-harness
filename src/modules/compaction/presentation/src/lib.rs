// SPDX-License-Identifier: AGPL-3.0-or-later

//! Compaction module protocol surface: the `compaction.*` requests and the
//! `compaction.changed` event. The requests and their handlers come with the
//! host wiring.

pub mod contracts;
pub mod handlers;
