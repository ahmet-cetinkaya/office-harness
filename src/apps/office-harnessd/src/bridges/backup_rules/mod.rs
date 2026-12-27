// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rules that the office backup holds as data (0061).

pub mod agents;
pub mod cards;
pub mod check;
pub mod coverage;
pub mod links;
pub mod memory;
pub mod names;
pub mod projects;
pub mod schedules;
pub mod settings;
pub mod tasks;
pub mod teams;
pub mod templates;
pub mod tree;

#[cfg(test)]
#[path = "source_scan.tests.rs"]
mod source_scan_tests;
