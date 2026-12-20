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
