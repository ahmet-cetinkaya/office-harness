// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn flags_zero_width_and_direction_characters() {
    for character in ['\u{200B}', '\u{200D}', '\u{202E}', '\u{2066}', '\u{FEFF}'] {
        assert!(is_format_char(character), "{character:?}");
    }
}

#[test]
fn flags_the_blanks_that_are_no_format_characters() {
    for character in ['\u{034F}', '\u{115F}', '\u{2800}', '\u{3164}'] {
        assert!(is_format_char(character), "{character:?}");
    }
}

#[test]
fn keeps_letters_spaces_and_variation_selectors() {
    for character in ['a', ' ', 'ç', '\u{FE0F}', '\u{1F600}'] {
        assert!(!is_format_char(character), "{character:?}");
    }
}
