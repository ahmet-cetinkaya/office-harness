// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn each_end_reason_reads_back_from_its_text() {
    for reason in [
        DeliveryEnd::Submitted,
        DeliveryEnd::Withdrawn,
        DeliveryEnd::CutOff,
    ] {
        assert_eq!(reason.to_string().parse::<DeliveryEnd>(), Ok(reason));
    }
    assert_eq!(DeliveryEnd::CutOff.to_string(), "cut_off");
}

#[test]
fn an_unknown_end_reason_is_refused() {
    assert_eq!(
        "later".parse::<DeliveryEnd>(),
        Err(AgentError::UnknownDeliveryEnd("later".to_owned()))
    );
}
