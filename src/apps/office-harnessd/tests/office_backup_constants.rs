// SPDX-License-Identifier: AGPL-3.0-or-later

//! The values that the backup domain keeps for itself, because a domain crate
//! may not depend on `shared/wire` or on the secret module, must equal the
//! originals (0061 plan D6, D5).

use secret_domain::SecretName;

#[test]
fn the_file_size_limit_of_the_domain_equals_the_wire_value() {
    assert_eq!(backup_domain::MAX_FILE_BYTES, wire::MAX_FILE_BYTES);
}

#[test]
fn the_chunk_size_of_the_domain_equals_the_wire_value() {
    assert_eq!(backup_domain::CHUNK_BYTES, wire::CHUNK_BYTES);
}

#[test]
fn a_page_and_a_chunk_stay_under_a_frame_once_in_base64() {
    for raw_bytes in [wire::CHUNK_BYTES, wire::PAGE_BYTES] {
        let base64_bytes = raw_bytes.div_ceil(3) * 4;
        assert!(base64_bytes < wire::MAX_FRAME_BYTES, "{raw_bytes} bytes");
    }
}

#[test]
fn the_secret_name_rule_of_the_domain_equals_the_secret_modules_rule() {
    let longest = "A".repeat(backup_domain::SECRET_NAME_MAX_CHARS);
    let too_long = "A".repeat(backup_domain::SECRET_NAME_MAX_CHARS + 1);
    let names = [
        "",
        "A",
        "API_KEY",
        "A1_2",
        "a",
        "Api",
        "1A",
        "_A",
        "A-B",
        "A B",
        "A\u{e9}",
        "\u{c9}A",
        "A\n",
        longest.as_str(),
        too_long.as_str(),
    ];
    for name in names {
        assert_eq!(
            backup_domain::is_secret_name(name),
            SecretName::parse(name).is_ok(),
            "the rules differ for {name:?}"
        );
    }
}
