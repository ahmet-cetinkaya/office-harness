// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_lowercase_uuid_is_an_id() {
    assert!(is_cli_session_id("0a1b2c3d-0000-4000-8000-000000000001"));
}

#[test]
fn a_slash_dots_upper_case_or_a_wrong_shape_is_no_id() {
    let forms = [
        "",
        "../../../../etc/passwd",
        "0a1b2c3d-0000-4000-8000-00000000/001",
        "0a1b2c3d-0000-4000-8000-0000000000..",
        "0A1B2C3D-0000-4000-8000-000000000001",
        "0a1b2c3d00004000800000000000000001ab",
        "0a1b2c3d-0000-4000-8000-00000000000g",
        "0a1b2c3d-0000-4000-8000-0000000000012",
        " 0a1b2c3d-0000-4000-8000-000000000001",
        "0a1b2c3d-0000-4000-8000-000000000001\n",
    ];
    for form in forms {
        assert!(!is_cli_session_id(form), "{form:?}");
    }
}
