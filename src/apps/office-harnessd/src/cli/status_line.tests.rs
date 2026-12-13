// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const SESSION: &str = "11111111-1111-1111-1111-111111111111";

fn arguments(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

#[test]
fn the_port_the_session_and_the_decoded_command_are_read() {
    let encoded = URL_SAFE_NO_PAD.encode("echo 'hi there'");
    let request = read_request(&arguments(&["4321", SESSION, &encoded])).expect("request");

    assert_eq!(
        request,
        HelperRequest {
            port: 4321,
            session: SESSION.to_owned(),
            person_command: Some("echo 'hi there'".to_owned()),
        }
    );
}

#[test]
fn no_third_argument_means_no_person_command() {
    let request = read_request(&arguments(&["4321", SESSION])).expect("request");

    assert_eq!(request.person_command, None);
}

#[test]
fn any_other_form_gives_no_request() {
    let encoded = URL_SAFE_NO_PAD.encode("true");
    for bad in [
        arguments(&[]),
        arguments(&["4321"]),
        arguments(&["port", SESSION]),
        arguments(&["99999", SESSION]),
        arguments(&["4321", ""]),
        arguments(&["4321", "a/b"]),
        arguments(&["4321", "a\r\nHost: x"]),
        arguments(&["4321", SESSION, "***"]),
        arguments(&["4321", SESSION, &encoded, "extra"]),
    ] {
        assert_eq!(read_request(&bad), None, "{bad:?}");
    }
}
