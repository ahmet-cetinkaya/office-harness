// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn every_status_round_trips_through_its_text() {
    for status in CardStatus::ALL {
        assert_eq!(status.as_text().parse::<CardStatus>(), Ok(status));
    }
}

#[test]
fn statuses_come_in_column_order() {
    let texts: Vec<_> = CardStatus::ALL.map(CardStatus::as_text).to_vec();
    assert_eq!(texts, ["todo", "doing", "blocked", "done"]);
}

#[test]
fn rejects_an_unknown_status() {
    assert_eq!(
        "later".parse::<CardStatus>(),
        Err(CardStatusError("later".to_owned()))
    );
}
