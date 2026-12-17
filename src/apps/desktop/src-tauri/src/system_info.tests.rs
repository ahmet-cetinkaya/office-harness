// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_pretty_name_of_os_release_is_the_system_name() {
    let contents = "NAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\n";
    assert_eq!(
        os_release_name(contents).as_deref(),
        Some("Ubuntu 24.04.1 LTS")
    );
}

#[test]
fn without_a_pretty_name_the_name_and_the_version_id_make_the_system_name() {
    let contents = "NAME='Fedora Linux'\nVERSION_ID=41\n";
    assert_eq!(
        os_release_name(contents).as_deref(),
        Some("Fedora Linux 41")
    );
    assert_eq!(
        os_release_name("NAME=\"Arch Linux\"\n").as_deref(),
        Some("Arch Linux")
    );
}

#[test]
fn an_os_release_without_a_name_or_with_an_empty_one_gives_none() {
    assert_eq!(os_release_name(""), None);
    assert_eq!(os_release_name("VERSION_ID=1\nPRETTY_NAME=\"\"\n"), None);
}

#[test]
fn the_session_type_chooses_the_display_server() {
    let environment = DisplayEnvironment {
        session_type: Some("Wayland"),
        display: Some(":0"),
        ..DisplayEnvironment::default()
    };
    assert_eq!(display_server(environment), Some("Wayland"));
    let environment = DisplayEnvironment {
        session_type: Some("x11"),
        wayland_display: Some("wayland-0"),
        ..DisplayEnvironment::default()
    };
    assert_eq!(display_server(environment), Some("X11"));
}

#[test]
fn the_display_variables_choose_the_display_server_when_the_session_type_does_not() {
    let environment = DisplayEnvironment {
        session_type: Some("tty"),
        wayland_display: Some("wayland-0"),
        display: Some(":0"),
    };
    assert_eq!(display_server(environment), Some("Wayland"));
    let environment = DisplayEnvironment {
        display: Some(":0"),
        ..DisplayEnvironment::default()
    };
    assert_eq!(display_server(environment), Some("X11"));
}

#[test]
fn no_display_variable_leaves_the_display_server_unknown() {
    let environment = DisplayEnvironment {
        session_type: Some(" "),
        wayland_display: Some(""),
        display: None,
    };
    assert_eq!(display_server(environment), None);
}

#[test]
fn the_account_name_falls_back_to_the_last_folder_of_the_home_folder() {
    assert_eq!(account_from_home("/home/person").as_deref(), Some("person"));
    assert_eq!(account_from_home("/"), None);
}

#[test]
fn the_reading_names_the_architecture_and_the_computer() {
    let info = read("work-pc".to_owned());
    assert_eq!(info.architecture, std::env::consts::ARCH);
    assert_eq!(info.computer_name, "work-pc");
}
