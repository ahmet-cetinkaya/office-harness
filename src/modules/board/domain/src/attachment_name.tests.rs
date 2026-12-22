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

#[test]
fn a_copy_name_has_no_separator_and_no_leading_dot() {
    let id = AttachmentId::from_u128(7);
    for (name, expected) in [
        ("../x", "___x"),
        (".git/hooks/pre-commit", "_git_hooks_pre-commit"),
        (".claude/settings.json", "_claude_settings.json"),
        ("a\\b.txt", "a_b.txt"),
        ("notes.v2.txt", "notes.v2.txt"),
    ] {
        let copy = AttachmentName::parse(name)
            .expect("name")
            .copy_file_name(id);
        assert_eq!(copy, format!("{id}-{expected}"), "{name}");
    }
}

#[test]
fn a_long_copy_name_is_cut_in_the_stem_to_fit_255_bytes_and_keeps_its_extension() {
    let id = AttachmentId::from_u128(7);
    for stem in ["a".repeat(250), "\u{00e9}".repeat(120)] {
        let name = AttachmentName::parse(&format!("{stem}.json")).expect("name");

        let copy = name.copy_file_name(id);

        assert!(copy.len() <= 255, "{}", copy.len());
        assert!(copy.starts_with(&format!("{id}-")));
        assert_eq!(&copy[copy.len() - 5..], ".json");
    }
}
