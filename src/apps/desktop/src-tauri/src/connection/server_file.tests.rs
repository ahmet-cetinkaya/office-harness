// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const APP_BUILD: &str = "aa11";

fn server_file(protocol: u16, version: &str) -> ServerFile {
    ServerFile {
        port: 4000,
        protocol,
        version: version.to_owned(),
        build: Some(APP_BUILD.to_owned()),
        layout: None,
    }
}

fn server_file_of_build(build: Option<&str>) -> ServerFile {
    ServerFile {
        build: build.map(str::to_owned),
        ..server_file(PROTOCOL_VERSION, "0.1.0")
    }
}

#[test]
fn reads_the_layout_that_a_newer_server_writes_and_ignores_it_when_absent() {
    let text = r#"{"port":4000,"protocol":1,"version":"0.1.0","layout":"legacy"}"#;

    let file = ServerFile::parse(text).expect("valid");

    assert_eq!(file.layout.as_deref(), Some("legacy"));
}

#[test]
fn parses_the_file_the_server_writes() {
    let text =
        r#"{"port":4000,"pid":9,"protocol":1,"version":"0.1.0","build":"aa11","start_nonce":"ab"}"#;

    assert_eq!(
        ServerFile::parse(text).expect("valid"),
        server_file(1, "0.1.0")
    );
}

#[test]
fn rejects_text_that_is_not_a_server_file() {
    assert!(ServerFile::parse("{\"port\":\"x\"}").is_err());
    assert!(ServerFile::parse("").is_err());
}

#[test]
fn the_same_protocol_and_version_are_compatible() {
    assert_eq!(
        server_file(PROTOCOL_VERSION, "0.1.0").incompatibility("0.1.0", Some(APP_BUILD)),
        None
    );
}

#[test]
fn another_version_can_be_restarted() {
    let found = server_file(PROTOCOL_VERSION, "0.0.9").incompatibility("0.1.0", Some(APP_BUILD));

    assert_eq!(
        found,
        Some(Incompatibility {
            server_version: "0.0.9".to_owned(),
            app_version: "0.1.0".to_owned(),
            can_restart: true,
        })
    );
}

#[test]
fn another_protocol_cannot_be_restarted() {
    let found =
        server_file(PROTOCOL_VERSION + 1, "0.1.0").incompatibility("0.1.0", Some(APP_BUILD));

    assert_eq!(found.map(|found| found.can_restart), Some(false));
}

#[test]
fn a_server_file_from_before_build_ids_parses_without_one() {
    let text = r#"{"port":4000,"pid":9,"protocol":1,"version":"0.1.0","start_nonce":"ab"}"#;

    assert_eq!(ServerFile::parse(text).expect("valid").build, None);
}

#[test]
fn another_build_of_the_same_version_can_be_restarted() {
    let found = server_file_of_build(Some("bb22")).incompatibility("0.1.0", Some(APP_BUILD));

    assert_eq!(
        found,
        Some(Incompatibility {
            server_version: "0.1.0".to_owned(),
            app_version: "0.1.0".to_owned(),
            can_restart: true,
        })
    );
}

#[test]
fn a_server_without_a_build_id_is_another_build() {
    let found = server_file_of_build(None).incompatibility("0.1.0", Some(APP_BUILD));

    assert_eq!(found.map(|found| found.can_restart), Some(true));
}

#[test]
fn without_its_own_build_id_the_app_compares_versions_only() {
    assert_eq!(
        server_file_of_build(None).incompatibility("0.1.0", None),
        None
    );
    assert_eq!(
        server_file_of_build(Some("bb22")).incompatibility("0.1.0", None),
        None
    );
}
