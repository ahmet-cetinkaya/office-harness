// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_name_of_a_provider_a_variant_or_a_gateway_is_plain() {
    for name in ["opus", "p/m#high", "p/m:free", "vendor.model-1@eu", "模型"] {
        assert!(is_plain_name(name, true), "{name}");
    }
}

#[test]
fn a_name_that_could_change_the_command_is_not_plain() {
    for name in [
        "",
        "-m",
        "a b",
        "a\tb",
        "a\"b",
        "a'b",
        "a\\b",
        "a\u{1b}[2Jb",
    ] {
        assert!(!is_plain_name(name, false), "{name:?}");
    }
}

#[test]
fn the_characters_of_a_batch_script_are_refused_on_windows_only() {
    for name in [
        "a%b", "a!b", "a&b", "a|b", "a<b", "a>b", "a^b", "a(b", "a)b",
    ] {
        assert!(is_plain_name(name, false), "{name}");
        assert!(!is_plain_name(name, true), "{name}");
    }
}
