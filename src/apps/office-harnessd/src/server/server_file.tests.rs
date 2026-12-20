// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::Value;

use super::*;

#[test]
fn the_file_holds_the_contract_fields() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("server.json");

    write_server_file(&path, 4242, "abcd", Layout::Private).expect("write");

    let text = std::fs::read_to_string(&path).expect("read");
    let file: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(file["port"], 4242);
    assert_eq!(file["pid"], std::process::id());
    assert_eq!(file["protocol"], 1);
    assert_eq!(file["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(file["start_nonce"], "abcd");
    assert_eq!(file["layout"], "private");
}

#[test]
fn the_file_names_the_old_layout_while_it_is_served() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("server.json");

    write_server_file(&path, 4242, "abcd", Layout::Legacy).expect("write");

    let file: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    assert_eq!(file["layout"], "legacy");
}

#[test]
fn the_file_names_the_build_of_the_running_program() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("server.json");
    let program = std::env::current_exe().expect("running program");

    write_server_file(&path, 4242, "abcd", Layout::Private).expect("write");

    let file: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    let expected = wire::program_build_id(&program).expect("readable program");
    assert_eq!(file["build"], expected.as_str());
}
