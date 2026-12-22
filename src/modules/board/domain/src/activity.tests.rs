// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn every_kind_reads_back_from_its_text() {
    for kind in ActivityKind::ALL {
        assert_eq!(kind.as_text().parse::<ActivityKind>(), Ok(kind));
    }
}

#[test]
fn an_unknown_kind_is_refused() {
    assert!("renamed".parse::<ActivityKind>().is_err());
}

#[test]
fn only_the_first_two_kinds_can_start_the_history() {
    let starting: Vec<ActivityKind> = ActivityKind::ALL
        .into_iter()
        .filter(|kind| kind.starts_history())
        .collect();
    assert_eq!(
        starting,
        [ActivityKind::HistoryNotKept, ActivityKind::Created]
    );
}

#[test]
fn a_copy_of_an_attachment_has_its_own_kind_text() {
    assert_eq!(
        ActivityKind::AttachmentCopied.as_text(),
        "attachment_copied"
    );
}
