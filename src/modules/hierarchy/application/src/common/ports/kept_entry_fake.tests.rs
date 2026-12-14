// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::common::ports::LostRow;

#[test]
fn the_fake_records_every_call_in_order_and_fails_only_the_named_one() {
    let store = FakeKeptStore::default();
    let first = EntryId::from_u128(1);
    store.fail_on("remove");

    assert!(store.mark_typing(first, true).is_ok());
    assert_eq!(store.remove(first), Err(FAKE_STORE_FAILURE.to_owned()));
    assert!(store.checkpoint_log().is_ok());

    assert_eq!(
        store.calls(),
        vec![
            KeptCall::MarkTyping(first, true),
            KeptCall::Remove(first),
            KeptCall::CheckpointLog,
        ]
    );
}

#[test]
fn a_failure_ends_when_the_test_stops_it() {
    let store = FakeKeptStore::default();
    store.fail_on("load");
    assert!(store.load().is_err());

    store.stop_failing("load");

    assert_eq!(store.load().map(|load| load.readable.len()), Ok(0));
}

#[test]
fn the_alerts_keep_each_message() {
    let alerts = FakeKeptAlerts::default();
    alerts.store_failed("disk full");
    assert_eq!(alerts.messages(), vec!["disk full".to_owned()]);
}

#[test]
fn load_answers_what_the_test_set() {
    let store = FakeKeptStore::default();
    let lost = LostRow {
        rowid: 0,
        entry_id: None,
        target: None,
        run_id: Some(7),
        delivery_id: None,
    };
    store.set_load(KeptLoad {
        readable: Vec::new(),
        unreadable: vec![lost.clone()],
    });

    assert_eq!(store.load().map(|load| load.unreadable), Ok(vec![lost]));
}
