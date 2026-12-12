// SPDX-License-Identifier: AGPL-3.0-or-later

mod hold_service;

pub(crate) use hold_service::DirectiveSlot;
pub use hold_service::{
    BoardSlot, DefinitionSlot, GuardRefusal, HoldService, HoldsView, ScheduleSlot,
};
