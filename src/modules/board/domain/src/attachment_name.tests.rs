// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn kind_of(name: &str) -> Option<AttachmentKind> {
    AttachmentName::parse(name).expect("name").kind()
}

#[test]
fn a_blank_name_is_refused() {
    for blank in ["", "   ", "\t\n"] {
        assert_eq!(AttachmentName::parse(blank), Err(AttachmentRule::NameBlank));
    }
}

#[test]
fn the_length_limit_is_255_characters_not_bytes() {
    assert!(AttachmentName::parse(&"\u{e9}".repeat(NAME_MAX_CHARS)).is_ok());
    assert_eq!(
        AttachmentName::parse(&"a".repeat(NAME_MAX_CHARS + 1)),
        Err(AttachmentRule::NameTooLong {
            max: NAME_MAX_CHARS
        })
    );
}

#[test]
fn the_name_is_kept_as_sent() {
    let name = AttachmentName::parse("../../x.png").expect("name");
    assert_eq!(name.as_str(), "../../x.png");
    assert_eq!(name.kind(), Some(AttachmentKind::Png));
}

#[test]
fn the_kind_comes_from_the_extension_of_the_last_part() {
    assert_eq!(kind_of("shot.PNG"), Some(AttachmentKind::Png));
    assert_eq!(kind_of("notes.tar.txt"), Some(AttachmentKind::Text));
    assert_eq!(kind_of("a.png/run.sh"), None);
    assert_eq!(kind_of("a.png\\run.sh"), None);
    assert_eq!(kind_of("dir.png/readme"), None);
}

#[test]
fn a_name_with_no_stem_or_no_allowed_extension_has_no_kind() {
    for name in [".png", "png", "x.", "x.sh", "x.svg", "x.png.exe", "x.png "] {
        assert_eq!(kind_of(name), None, "{name:?}");
    }
}
