// SPDX-License-Identifier: AGPL-3.0-or-later

//! Wakes that a test holds in the wake book by hand, so a join, a settle, or a
//! second press meets a wake in a stage that no runner would stay in long
//! enough to look at (0059/T5).

use hierarchy_application::common::ports::{SettleScope, WakeMarks};
use kernel::AgentId;
use office_harnessd::bootstrap::Services;
use office_harnessd::bridges::{Claim, WakeBook, WakeCause, WakeStage, WakeTicket};
use office_harnessd::server::ResumeResult;

/// The wake of a directive from a sender that does not exist, held in `stage`.
pub async fn hold_wake_on_directive(
    services: &Services,
    agent_id: AgentId,
    sender_name: &str,
    stage: WakeStage,
) -> WakeTicket {
    let cause = WakeCause::Directive {
        sender: AgentId::generate(),
        sender_name: sender_name.to_owned(),
    };
    hold_wake(services, agent_id, cause, stage).await
}

/// A wake of `cause` that the agent had none of, held in `stage`.
pub async fn hold_wake(
    services: &Services,
    agent_id: AgentId,
    cause: WakeCause,
    stage: WakeStage,
) -> WakeTicket {
    let book = &services.hierarchy.wake_book;
    let Claim::Started(ticket) = book.claim(agent_id, cause).await else {
        panic!("the agent has a wake already");
    };
    book.set_stage(&ticket, stage);
    ticket
}

/// The marks that the watch of a wake gives the settle step.
struct HeldMarks<'a> {
    book: &'a WakeBook,
    ticket: &'a WakeTicket,
}

impl WakeMarks for HeldMarks<'_> {
    fn settle(&mut self) -> bool {
        self.book.mark_settling(self.ticket)
    }

    fn person_entry(&mut self) {}

    fn finish(&mut self) {}
}

/// Ends the held wake the way its watch does when it ends on hold or never
/// starts: the settle step takes every entry of the wake, then `finish`.
pub fn settle_and_finish(
    services: &Services,
    agent_id: AgentId,
    ticket: WakeTicket,
    reason: &str,
    result: ResumeResult,
) {
    let mut marks = HeldMarks {
        book: &services.hierarchy.wake_book,
        ticket: &ticket,
    };
    let took = services.hierarchy.send_directive.settle_wake(
        agent_id,
        reason,
        SettleScope::HeldWake,
        &mut marks,
    );
    assert!(took, "the settle step took the entries");
    ticket.finish(Some(result));
}
