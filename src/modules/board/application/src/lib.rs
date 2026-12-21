// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module use cases: list the cards, read one card, create, edit, move,
//! and delete a card, keep the files that are attached to a card, and clear the links to an agent or a project that is
//! gone. The store is a port; the host provides it, and passes in the
//! one lock that makes every change run one at a time.

pub mod common;
pub mod services;

#[cfg(test)]
mod attachment_board;
#[cfg(test)]
mod test_support;
