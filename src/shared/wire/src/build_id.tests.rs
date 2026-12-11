// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_build_id_is_the_sha256_of_the_bytes() {
    let folder = std::env::temp_dir().join(format!("wire-build-id-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let program = folder.join("program");
    std::fs::write(&program, b"abc").expect("program");

    let build_id = program_build_id(&program);
    std::fs::remove_dir_all(&folder).expect("clean up");

    assert_eq!(
        build_id.expect("readable"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn a_missing_program_has_no_build_id() {
    assert!(program_build_id(Path::new("/no/such/program")).is_err());
}
