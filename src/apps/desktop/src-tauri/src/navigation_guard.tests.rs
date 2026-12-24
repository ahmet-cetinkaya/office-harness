// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn url(address: &str) -> Url {
    Url::parse(address).unwrap()
}

#[test]
fn allows_the_app_origin_of_each_platform() {
    for address in [
        "tauri://localhost",
        "tauri://localhost/index.html",
        "http://tauri.localhost/",
        "https://tauri.localhost/index.html",
    ] {
        assert!(is_app_address(&url(address), None), "{address}");
    }
}

#[test]
fn allows_the_dev_server_origin_only_when_given() {
    let dev_origin = url("http://localhost:1420");
    assert!(is_app_address(
        &url("http://localhost:1420/board"),
        Some(&dev_origin)
    ));
    assert!(!is_app_address(&url("http://localhost:1420/board"), None));
    assert!(!is_app_address(
        &url("http://localhost:1421/"),
        Some(&dev_origin)
    ));
    assert!(!is_app_address(
        &url("https://localhost:1420/"),
        Some(&dev_origin)
    ));
}

#[test]
fn refuses_every_other_address() {
    let dev_origin = url("http://localhost:1420");
    for address in [
        "https://example.com",
        "file:///etc/passwd",
        "data:text/html,x",
        "javascript:x",
        "about:blank",
        "https://tauri.localhost.evil.example/",
        "https://user@tauri.localhost/",
        "https://tauri.localhost:8443/",
        "tauri://evil",
    ] {
        assert!(
            !is_app_address(&url(address), Some(&dev_origin)),
            "{address}"
        );
    }
}

#[test]
fn loads_a_frame_that_the_app_wrote_and_no_other_page_without_an_origin() {
    assert!(may_load(&url("about:srcdoc"), None));
    assert!(may_load(&url("tauri://localhost/"), None));
    for address in [
        "about:blank",
        "about:blank?x",
        "about:blank#srcdoc",
        "about:srcdoc?x",
        "about:srcdoc#x",
        "about:srcdocx",
        "data:text/html,x",
        "blob:tauri://localhost/6f1f7c1e-0000-4000-8000-000000000000",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "https://example.com",
        "https://example.com/about:srcdoc",
    ] {
        assert!(!may_load(&url(address), None), "{address}");
    }
}
