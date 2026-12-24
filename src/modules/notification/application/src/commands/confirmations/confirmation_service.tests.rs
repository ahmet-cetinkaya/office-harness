// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::{AgentId, Timestamp};
use notification_domain::{
    ConfirmationAction, ConfirmationItem, ConfirmationState, ConfirmationTargetKind,
};

use super::*;
use crate::test_support::{MemoryConfirmations, TestClock};

const NOW: i64 = 1_000;

fn service() -> ConfirmationService {
    ConfirmationService::new(
        Arc::new(MemoryConfirmations::default()),
        Arc::new(TestClock(Timestamp::from_unix_millis(NOW))),
    )
}

fn request(asker: u128, action: ConfirmationAction, target: u128) -> ConfirmationItem {
    ConfirmationItem::request(
        AgentId::from_u128(asker),
        "Ana".to_owned(),
        action,
        ConfirmationTargetKind::Agent,
        AgentId::from_u128(target).to_string(),
        "Bo".to_owned(),
        Timestamp::from_unix_millis(10),
    )
}

fn opened(outcome: Result<OpenedItem, OpenError>) -> (ConfirmationItem, Option<ConfirmationItem>) {
    let OpenedItem { item, replaced } = outcome.expect("opened");
    (item, replaced)
}

#[test]
fn an_opened_item_is_listed_open() {
    let confirmations = service();

    let (item, replaced) =
        opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));

    assert!(replaced.is_none());
    assert_eq!(confirmations.list_open().expect("list"), vec![item]);
}

#[test]
fn a_request_of_the_same_key_makes_the_open_one_stale_and_returns_it() {
    let confirmations = service();
    let (first, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));

    let (second, replaced) =
        opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));

    let replaced = replaced.expect("the first item is returned");
    assert_eq!(replaced.id, first.id);
    assert_eq!(replaced.state, ConfirmationState::Stale);
    assert_eq!(replaced.reason.as_deref(), Some(REASON_REPLACED));
    assert_eq!(confirmations.list_open().expect("list"), vec![second]);
    assert_eq!(confirmations.claim(&first.id).expect("claim"), None);
}

#[test]
fn another_key_does_not_replace() {
    let confirmations = service();
    confirmations
        .open(request(1, ConfirmationAction::ArchiveAgent, 2))
        .expect("open");

    let (_, replaced) = opened(confirmations.open(request(1, ConfirmationAction::DeleteAgent, 2)));

    assert!(replaced.is_none());
    assert_eq!(confirmations.list_open().expect("list").len(), 2);
}

#[test]
fn the_eleventh_open_item_of_an_asker_is_refused_with_the_reason() {
    let confirmations = service();
    for target in 0..MAX_OPEN_PER_ASKER as u128 {
        confirmations
            .open(request(1, ConfirmationAction::ArchiveAgent, 100 + target))
            .expect("open");
    }

    let outcome = confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 999));

    assert_eq!(
        outcome,
        Err(OpenError::Refused {
            reason: "10 requests wait for the person; wait until the person answers one"
        })
    );
    assert_eq!(
        confirmations.check_room(&request(1, ConfirmationAction::ArchiveAgent, 999)),
        Err(OpenError::Refused {
            reason: REASON_TOO_MANY_OPEN
        })
    );
    assert_eq!(confirmations.list_open().expect("list").len(), 10);
    opened(confirmations.open(request(2, ConfirmationAction::ArchiveAgent, 999)));
}

#[test]
fn a_replacing_request_at_the_cap_does_not_count_the_replaced_item() {
    let confirmations = service();
    for target in 0..MAX_OPEN_PER_ASKER as u128 {
        confirmations
            .open(request(1, ConfirmationAction::ArchiveAgent, 100 + target))
            .expect("open");
    }

    let replacing = request(1, ConfirmationAction::ArchiveAgent, 100);
    let room = confirmations.check_room(&replacing);
    let outcome = confirmations.open(replacing);

    assert_eq!(room, Ok(None));
    assert!(outcome.is_ok());
    assert_eq!(confirmations.list_open().expect("list").len(), 10);
}

#[test]
fn an_item_is_claimed_once() {
    let confirmations = service();
    let (item, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));

    let first = confirmations.claim(&item.id).expect("claim");
    let second = confirmations.claim(&item.id).expect("claim again");

    assert_eq!(first.expect("claimed").state, ConfirmationState::Deciding);
    assert_eq!(second, None);
}

#[test]
fn a_claimed_item_finishes_once_with_its_reason_and_time() {
    let confirmations = service();
    let (item, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));
    confirmations.claim(&item.id).expect("claim");

    let finished = confirmations
        .finish(
            &item.id,
            ConfirmationState::Refused,
            Some("a switch is off"),
        )
        .expect("finish");
    let finished_again = confirmations
        .finish(&item.id, ConfirmationState::Accepted, None)
        .expect("finish again");

    let stored = confirmations.get(&item.id).expect("get").expect("kept");
    assert!(finished);
    assert!(!finished_again);
    assert_eq!(stored.state, ConfirmationState::Refused);
    assert_eq!(stored.reason.as_deref(), Some("a switch is off"));
    assert_eq!(stored.decided_at, Some(Timestamp::from_unix_millis(NOW)));
}

#[test]
fn an_open_item_does_not_finish_and_a_state_that_is_no_end_changes_nothing() {
    let confirmations = service();
    let (item, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));

    let from_open = confirmations
        .finish(&item.id, ConfirmationState::Accepted, None)
        .expect("finish");
    confirmations.claim(&item.id).expect("claim");
    let to_declined = confirmations
        .finish(&item.id, ConfirmationState::Declined, None)
        .expect("finish");

    assert!(!from_open);
    assert!(!to_declined);
    let stored = confirmations.get(&item.id).expect("get").expect("kept");
    assert_eq!(stored.state, ConfirmationState::Deciding);
}

#[test]
fn a_decline_works_once_and_only_on_an_open_item() {
    let confirmations = service();
    let (item, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));

    let declined = confirmations.decline(&item.id).expect("decline");
    let again = confirmations.decline(&item.id).expect("decline again");

    assert_eq!(
        declined.expect("declined").state,
        ConfirmationState::Declined
    );
    assert_eq!(again, None);
    assert_eq!(confirmations.claim(&item.id).expect("claim"), None);
}

#[test]
fn an_agent_removal_makes_its_open_items_stale_as_asker_and_as_target() {
    let confirmations = service();
    confirmations
        .open(request(1, ConfirmationAction::ArchiveAgent, 2))
        .expect("asked by it");
    confirmations
        .open(request(3, ConfirmationAction::DeleteAgent, 1))
        .expect("aimed at it");
    confirmations
        .open(request(3, ConfirmationAction::ArchiveAgent, 4))
        .expect("unrelated");

    let stale = confirmations
        .make_stale_for(AgentId::from_u128(1), "the agent was archived")
        .expect("stale");

    assert_eq!(stale.len(), 2);
    assert!(
        stale
            .iter()
            .all(|item| item.state == ConfirmationState::Stale
                && item.reason.as_deref() == Some("the agent was archived"))
    );
    assert_eq!(confirmations.list_open().expect("list").len(), 1);
}

#[test]
fn a_target_change_makes_only_its_open_grant_items_stale() {
    let confirmations = service();
    confirmations
        .open(request(1, ConfirmationAction::GrantSecret, 2))
        .expect("grant");
    confirmations
        .open(request(1, ConfirmationAction::ArchiveAgent, 2))
        .expect("archive");
    confirmations
        .open(request(1, ConfirmationAction::GrantSecret, 3))
        .expect("other target");

    let stale = confirmations
        .make_grant_items_stale(AgentId::from_u128(2), "the command changed")
        .expect("stale");

    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].action, ConfirmationAction::GrantSecret);
    assert_eq!(confirmations.list_open().expect("list").len(), 2);
}

#[test]
fn a_deleted_target_and_a_stopped_decision_make_items_stale() {
    let confirmations = service();
    let (aimed, _) = opened(confirmations.open(request(1, ConfirmationAction::DeleteTeam, 7)));
    let (claimed, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 8)));
    confirmations.claim(&claimed.id).expect("claim");

    let by_target = confirmations
        .make_stale_of_target(&aimed.target_id, "the team was deleted")
        .expect("stale");
    let interrupted = confirmations
        .make_deciding_stale("the office stopped")
        .expect("stale");

    assert_eq!(by_target.len(), 1);
    assert_eq!(by_target[0].id, aimed.id);
    assert_eq!(interrupted.len(), 1);
    assert_eq!(interrupted[0].id, claimed.id);
    assert_eq!(confirmations.list_open().expect("list").len(), 0);
}

#[test]
fn an_asker_lists_its_open_items_and_the_recent_ones() {
    let confirmations = service();
    let (kept, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));
    confirmations
        .open(request(2, ConfirmationAction::ArchiveAgent, 3))
        .expect("other asker");

    let listed = confirmations
        .list_for_asker(AgentId::from_u128(1), NOW)
        .expect("list");
    confirmations.decline(&kept.id).expect("decline");
    let after_decline = confirmations
        .list_for_asker(AgentId::from_u128(1), NOW)
        .expect("list");
    let since_creation = confirmations
        .list_for_asker(AgentId::from_u128(1), 10)
        .expect("list");

    assert_eq!(listed.len(), 1);
    assert_eq!(after_decline, vec![]);
    assert_eq!(since_creation.len(), 1);
}

#[test]
fn a_prune_deletes_only_items_decided_before_the_cutoff() {
    let confirmations = service();
    let (old, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 2)));
    let (open, _) = opened(confirmations.open(request(1, ConfirmationAction::ArchiveAgent, 3)));
    confirmations.decline(&old.id).expect("decline");

    let kept_when_before = confirmations.prune(NOW).expect("prune");
    let removed = confirmations.prune(NOW + 1).expect("prune");

    assert_eq!(kept_when_before, 0);
    assert_eq!(removed, 1);
    assert_eq!(confirmations.get(&old.id).expect("get"), None);
    assert!(confirmations.get(&open.id).expect("get").is_some());
}
