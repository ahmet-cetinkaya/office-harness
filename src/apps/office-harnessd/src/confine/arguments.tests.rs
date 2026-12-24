// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn arguments(texts: &[&str]) -> Vec<OsString> {
    texts.iter().map(OsString::from).collect()
}

#[test]
fn a_session_reads_its_files_and_its_program() {
    let parsed = ShimArguments::parse(&arguments(&[
        "--data-folder",
        "/office",
        "--pid-file",
        "/office/hooks/s/pid",
        "--status-socket",
        "@c-s",
        "--",
        "claude",
        "--resume",
    ]))
    .expect("valid");

    assert!(!parsed.is_probe);
    assert_eq!(parsed.data_folder, PathBuf::from("/office"));
    assert_eq!(parsed.pid_file, Some(PathBuf::from("/office/hooks/s/pid")));
    assert_eq!(parsed.status_address, Some(OsString::from("@c-s")));
    assert_eq!(parsed.program, arguments(&["claude", "--resume"]));
}

#[test]
fn a_probe_needs_no_program_and_a_session_does() {
    let probe = ShimArguments::parse(&arguments(&["--probe", "--data-folder", "/office"]));
    let session = ShimArguments::parse(&arguments(&["--data-folder", "/office"]));

    assert!(probe.expect("probe").is_probe);
    assert_eq!(session, Err(ArgumentError::NoProgram));
    let printing = ShimArguments::parse(&arguments(&["--print-profile", "--data-folder", "/o"]));
    assert!(printing.expect("print").prints_profile);
}

#[test]
fn a_missing_data_folder_or_an_unknown_flag_is_refused() {
    assert_eq!(
        ShimArguments::parse(&arguments(&["--probe"])),
        Err(ArgumentError::Required("--data-folder"))
    );
    assert_eq!(
        ShimArguments::parse(&arguments(&["--verbose", "--data-folder", "/office"])),
        Err(ArgumentError::Unknown("--verbose".to_owned()))
    );
}

#[test]
fn the_first_process_reads_back_what_the_shim_writes() {
    let written = InitArguments {
        is_probe: false,
        sync_fd: 5,
        report_fd: 7,
        user: 1000,
        group: 100,
        program: arguments(&["sh", "-c", "-- not an option"]),
    };

    let read = InitArguments::parse(&written.to_arguments()).expect("valid");

    assert_eq!(read, written);
}

#[test]
fn the_first_process_gets_no_covered_path_on_its_command_line() {
    // The command line of the first process is readable inside the session
    // (`/proc/1/cmdline`), so the covered paths go on the release pipe.
    let parsed = InitArguments::parse(&arguments(&["--covered", "/a/private"]));

    assert_eq!(parsed, Err(ArgumentError::Unknown("--covered".to_owned())));
}

#[test]
fn the_first_process_needs_every_number() {
    let parsed = InitArguments::parse(&arguments(&["--sync-fd", "5", "--report-fd", "x"]));

    assert_eq!(parsed, Err(ArgumentError::NotANumber("--report-fd")));
    assert_eq!(
        InitArguments::parse(&arguments(&["--sync-fd", "5"])),
        Err(ArgumentError::Required("--report-fd"))
    );
}

#[test]
fn the_stage_reads_back_what_the_shim_writes() {
    let written = ShimArguments {
        is_probe: false,
        prints_profile: false,
        only_hidden: true,
        data_folder: PathBuf::from("/office"),
        pid_file: Some(PathBuf::from("/office/hooks/s/pid")),
        status_address: Some(OsString::from("@c-s")),
        instructions_file: Some(PathBuf::from("/office/instructions/s.md")),
        verdict_fd: Some(9),
        program: arguments(&["claude", "--", "x"]),
    };

    let read = ShimArguments::parse(&written.to_arguments()).expect("valid");

    assert_eq!(read, written);
}
