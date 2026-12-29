// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn is_service(command: &str) -> bool {
    let command: Vec<OsString> = command.split(' ').map(OsString::from).collect();
    is_shared_service(&command)
}

#[test]
fn the_shared_service_is_known_by_its_command_line() {
    for command in [
        "opencode serve --service",
        "/usr/local/bin/opencode serve --service",
        "/nix/store/x-opencode/bin/.opencode-wrapped serve --service",
        "node /usr/lib/node_modules/opencode/bin/opencode serve --service",
        "opencode serve --port 4096 --service",
    ] {
        assert!(is_service(command), "{command}");
    }
}

#[test]
fn a_server_of_one_agent_and_another_program_are_not_the_service() {
    for command in [
        "opencode --standalone",
        "/usr/bin/opencode serve --stdio --port 0",
        "opencode serve",
        "opencode",
        "serve --service",
        "other serve --service",
        "opencode run serve --service",
        "",
    ] {
        assert!(!is_service(command), "{command}");
    }
}
