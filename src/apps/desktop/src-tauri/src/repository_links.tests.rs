// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const REPOSITORY_URL: &str = "https://github.com/ahmet-cetinkaya/office-harness";

#[test]
fn accepts_the_repository_and_its_pages() {
    for address in [
        REPOSITORY_URL.to_owned(),
        format!("{REPOSITORY_URL}/issues"),
        format!("{REPOSITORY_URL}/releases/tag/v0.2.0-rc.1"),
        format!("{REPOSITORY_URL}/blob/main/LICENSE"),
    ] {
        assert!(repository_link(&address).is_some(), "{address}");
    }
}

#[test]
fn refuses_every_other_address() {
    for address in [
        "",
        "https://github.com/ahmet-cetinkaya",
        "https://github.com/ahmet-cetinkaya/office-harness-other",
        "https://github.com/ahmet-cetinkaya/office-harness.evil.example",
        "https://github.com.evil.example/ahmet-cetinkaya/office-harness",
        "https://github.com:8443/ahmet-cetinkaya/office-harness",
        "https://user@github.com/ahmet-cetinkaya/office-harness",
        "http://github.com/ahmet-cetinkaya/office-harness",
        "file:///home",
        "https://example.com/https://github.com/ahmet-cetinkaya/office-harness",
    ] {
        assert!(repository_link(address).is_none(), "{address:?}");
    }
}

#[test]
fn a_path_cannot_climb_out_of_the_repository() {
    for address in [
        "https://github.com/ahmet-cetinkaya/office-harness/../../login/oauth/authorize?scope=repo",
        "https://github.com/ahmet-cetinkaya/office-harness/%2e%2e/%2E%2E/attacker/phish",
        "https://github.com/ahmet-cetinkaya/office-harness/..%2f..%2fattacker",
        "https://github.com/ahmet-cetinkaya/office-harness/\\..\\..\\attacker",
    ] {
        let opened = repository_link(address).map(|url| url.to_string());
        let stays_inside = opened
            .as_deref()
            .is_none_or(|url| url.starts_with(&format!("{REPOSITORY_URL}/")));
        assert!(stays_inside, "{address:?} opens {opened:?}");
    }
}

#[test]
fn refuses_an_encoded_separator_in_the_path() {
    for address in [
        format!("{REPOSITORY_URL}/..%2f..%2fattacker"),
        format!("{REPOSITORY_URL}/issues%2F1"),
        format!("{REPOSITORY_URL}/%5c..%5cattacker"),
        format!("{REPOSITORY_URL}/issues%5C1"),
    ] {
        assert!(repository_link(&address).is_none(), "{address:?}");
    }
}

#[test]
fn an_encoded_separator_outside_the_path_is_accepted() {
    let address = format!("{REPOSITORY_URL}/issues?q=label%2Fbug");
    assert!(repository_link(&address).is_some(), "{address:?}");
}

#[test]
fn an_outside_address_is_refused_before_anything_opens() {
    let refusal = open_repository_link("https://example.com").expect_err("refused");
    assert!(matches!(refusal, RepositoryLinkError::OutsideRepository));
}

#[test]
fn accepts_only_the_support_page_outside_the_repository() {
    assert!(support_link("https://ahmetcetinkaya.me/donate/").is_some());
    for address in [
        "",
        "https://ahmetcetinkaya.me",
        "https://ahmetcetinkaya.me/donate",
        "https://ahmetcetinkaya.me/donate/?next=https://example.com",
        "https://ahmetcetinkaya.me/donate/../other",
        "https://ahmetcetinkaya.me:8443/donate/",
        "https://user@ahmetcetinkaya.me/donate/",
        "http://ahmetcetinkaya.me/donate/",
        "https://ahmetcetinkaya.me.evil.example/donate/",
        "https://example.com/donate/",
    ] {
        assert!(support_link(address).is_none(), "{address:?}");
    }
}
