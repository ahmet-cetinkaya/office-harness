// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn round_trips_through_text() {
    let card_id = CardId::generate();
    assert_eq!(card_id.to_string().parse::<CardId>(), Ok(card_id));
}

#[test]
fn rejects_text_that_is_not_a_uuid() {
    assert_eq!(
        "not-an-id".parse::<CardId>(),
        Err(CardIdError("not-an-id".to_owned()))
    );
}
