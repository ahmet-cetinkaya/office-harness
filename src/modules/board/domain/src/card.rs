// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{CardId, CardNote, CardStatus, CardTitle, Changer};

/// How many cards the board may hold.
pub const CARD_CAP: u32 = 200;

/// One task on the board. `seq` orders the cards of the board; `version`
/// starts at 1 and rises by 1 with each kept change by a window or an agent.
/// `revision` rises by 1 with every kept change of the card, the office's
/// clear of a gone link included, so a window can tell which of two states of
/// the same card is newer. `created_at` and `changed_at` are milliseconds
/// since the epoch; a card made before the board kept times has neither.
/// `comment_count` and `attachment_count` are the numbers of its comments and
/// attachments. The
/// project and the assignee are ids of the host's office; the board never
/// reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: CardId,
    pub title: CardTitle,
    pub note: CardNote,
    pub status: CardStatus,
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
    pub changer: Changer,
    pub seq: i64,
    pub version: i64,
    pub revision: i64,
    pub created_at: Option<i64>,
    pub changed_at: Option<i64>,
    pub comment_count: u32,
    pub attachment_count: u32,
}
