// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module use cases: list the cards, read one card, create a card, and
//! move a card. The store is a port; the host provides it, and passes in the
//! one lock that makes every change run one at a time.

pub mod common;
pub mod services;

#[cfg(test)]
mod test_support;
