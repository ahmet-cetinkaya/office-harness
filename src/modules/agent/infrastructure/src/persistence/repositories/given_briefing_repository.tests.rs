// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_cut_parts_column_reads_back_as_written() {
    let cut_parts = vec![CutPart::MemberNames, CutPart::Persona];

    let column = column_of(&cut_parts);

    assert_eq!(column.as_deref(), Some("member_names,persona"));
    assert_eq!(
        parts_of(column.as_deref().unwrap_or_default()),
        Some(cut_parts)
    );
}

#[test]
fn no_cut_part_is_stored_as_null_and_reads_as_none() {
    assert_eq!(column_of(&[]), None);
    assert_eq!(parts_of(""), Some(Vec::new()));
}

#[test]
fn an_unknown_cut_part_word_is_refused() {
    assert_eq!(parts_of("member_names,colour"), None);
}
