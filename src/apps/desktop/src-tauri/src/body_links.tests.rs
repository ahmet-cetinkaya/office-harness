// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn accepts_web_and_mail_addresses_in_any_case() {
    for address in [
        "http://example.com/a?b=c#d",
        "https://example.com",
        "mailto:someone@example.com",
        "HTTP://example.com",
        "HtTpS://example.com",
        "MAILTO:someone@example.com",
    ] {
        assert!(body_link(address).is_some(), "{address}");
    }
}

#[test]
fn refuses_every_other_scheme() {
    for address in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "data:text/html,x",
        "ftp://example.com/file",
        "about:blank",
        "tauri://localhost",
        "example.com",
        "/relative/path",
    ] {
        assert!(body_link(address).is_none(), "{address}");
    }
}

#[test]
fn refuses_an_address_that_would_need_trimming() {
    for address in [
        "",
        " https://example.com",
        "https://example.com ",
        "\thttps://example.com",
        "https://exa\nmple.com",
        "https://example.com\u{0}",
    ] {
        assert!(body_link(address).is_none(), "{address:?}");
    }
}

#[test]
fn names_the_refusal_without_the_address() {
    let error = open_body_link("file:///etc/passwd").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the address was not opened: only web and mail addresses open"
    );
}
