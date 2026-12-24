// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;

use super::*;

const ID: &str = "11111111-2222-4333-8444-555555555555";

fn words(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn plan<'a>(
    fixed: &'a [String],
    flags: &'a [String],
    session_name: Option<&'a str>,
) -> SessionPlan<'a> {
    SessionPlan {
        fixed_arguments: fixed,
        flags,
        startup_prompt: None,
        proposed_cli_session_id: ID,
        session_name,
        briefing_arguments: &[],
    }
}

fn new_session(fixed: &[&str], flags: &[&str], session_name: Option<&str>) -> SessionCommand {
    PiAdapter.new_session(&plan(&words(fixed), &words(flags), session_name))
}

fn continue_session(fixed: &[&str], flags: &[&str]) -> Option<SessionCommand> {
    PiAdapter.continue_session(&plan(&words(fixed), &words(flags), None), "recorded-id")
}

#[test]
fn a_new_session_adds_only_its_id_after_the_arguments_and_flags() {
    let command = new_session(&["--model", "x"], &["--flag"], None);

    assert_eq!(
        command.arguments,
        words(&["--model", "x", "--flag", "--session-id", ID])
    );
    assert_eq!(command.cli_session_id.as_deref(), Some(ID));
    assert_eq!(command.note, None);
    assert!(!command.names_session);
}

#[test]
fn the_id_goes_before_a_double_dash_of_the_flags_never_into_prompt_text() {
    // A `--` of the flags makes the office add nothing, so nothing is
    // misplaced after it.
    let command = new_session(&[], &["--flag", "--", "text"], None);

    assert_eq!(command.arguments, words(&["--flag", "--", "text"]));
}

#[test]
fn a_task_session_passes_each_hostile_name_as_one_element() {
    for name in ["-x", "/quit", "a \"b\" c", "; rm -rf /", "$(x)"] {
        let command = new_session(&[], &[], Some(name));

        assert_eq!(
            command.arguments,
            words(&["--session-id", ID, "--name", name]),
            "{name}"
        );
        assert!(command.names_session);
    }
}

#[test]
fn a_continue_repeats_the_recorded_id_and_records_none_of_its_own() {
    let command = continue_session(&["--model", "x"], &[]).expect("continues");

    assert_eq!(
        command.arguments,
        words(&["--model", "x", "--session-id", "recorded-id"])
    );
    assert_eq!(command.cli_session_id, None);
    assert_eq!(command.typed_input, None);
}

#[test]
fn each_own_session_option_in_both_forms_adds_nothing_and_gives_the_first_note() {
    for option in OWN_SESSION_OPTIONS {
        for form in [option.to_owned(), format!("{option}=value")] {
            for in_flags in [false, true] {
                let (fixed, flags) = if in_flags {
                    (vec![], vec![form.clone()])
                } else {
                    (vec![form.clone()], vec![])
                };
                let session_plan = plan(&fixed, &flags, Some("a name"));

                let command = PiAdapter.new_session(&session_plan);

                assert_eq!(command.arguments, vec![form.clone()], "{form}");
                assert_eq!(command.cli_session_id, None, "{form}");
                assert_eq!(command.note.as_deref(), Some(OWN_SESSION_NOTE), "{form}");
                assert!(!command.names_session, "{form}");
                assert_eq!(
                    PiAdapter.continue_session(&session_plan, "recorded-id"),
                    None,
                    "{form}"
                );
            }
        }
    }
}

#[test]
fn a_double_dash_adds_nothing_and_gives_the_second_note() {
    for (fixed, flags) in [(&["--"][..], &[][..]), (&[][..], &["--", "text"][..])] {
        let command = new_session(fixed, flags, Some("a name"));

        assert_eq!(command.arguments, words(&[fixed, flags].concat()));
        assert_eq!(command.cli_session_id, None);
        assert_eq!(command.note.as_deref(), Some(END_OF_OPTIONS_NOTE));
        assert!(!command.names_session);
        assert_eq!(continue_session(fixed, flags), None);
    }
}

#[test]
fn an_own_option_after_a_double_dash_is_prompt_text_and_only_the_double_dash_counts() {
    let command = new_session(&[], &["--", "--continue"], None);

    assert_eq!(command.note.as_deref(), Some(END_OF_OPTIONS_NOTE));
}

#[test]
fn a_command_without_the_terminal_interface_is_marked_and_keeps_its_options() {
    for options in [
        &["-p"][..],
        &["--print"],
        &["--mode", "json"],
        &["--mode", "rpc"],
        &["--model", "x", "-p"],
    ] {
        let command = new_session(options, &[], None);

        assert!(command.without_terminal_interface, "{options:?}");
        assert_eq!(command.cli_session_id.as_deref(), Some(ID), "{options:?}");
        let continued = continue_session(options, &[]).expect("continues");
        assert!(continued.without_terminal_interface, "{options:?}");
    }
}

#[test]
fn a_command_with_the_terminal_interface_is_not_marked() {
    for options in [
        &[][..],
        &["--mode=rpc"],
        &["--mode", "text"],
        &["--", "-p"],
        &["--mode"],
    ] {
        assert!(
            !new_session(options, &[], None).without_terminal_interface,
            "{options:?}"
        );
    }
}

/// A repeatable stream of numbers, so the generated commands are the same on
/// every run.
struct Sequence(u64);

impl Sequence {
    fn next_below(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).expect("fits") % limit
    }
}

const GENERATED_WORDS: [&str; 16] = [
    "--model",
    "x",
    "-p",
    "--mode",
    "json",
    "--session",
    "--continue=1",
    "-r",
    "--",
    "text",
    "--no-session=a",
    "--tools",
    "-c",
    "--session-id",
    "--name",
    "--fork=z",
];

/// What the office should refuse, from the plain words of the command.
fn expected_refusal(arguments: &[String]) -> Option<&'static str> {
    for argument in arguments {
        if argument == "--" {
            return Some(END_OF_OPTIONS_NOTE);
        }
        let option = argument.split('=').next().expect("a first part");
        if OWN_SESSION_OPTIONS.contains(&option) {
            return Some(OWN_SESSION_NOTE);
        }
    }
    None
}

#[test]
fn for_generated_commands_the_office_adds_exactly_the_documented_arguments() {
    let mut sequence = Sequence(53);
    for _ in 0..200 {
        let length = sequence.next_below(6);
        let person: Vec<String> = (0..length)
            .map(|_| GENERATED_WORDS[sequence.next_below(GENERATED_WORDS.len())].to_owned())
            .collect();
        let split = sequence.next_below(person.len() + 1);
        let (fixed, flags) = person.split_at(split);
        let session_name = (sequence.next_below(2) == 0).then_some("a task");
        let session_plan = plan(fixed, flags, session_name);

        let command = PiAdapter.new_session(&session_plan);

        let mut expected = person.clone();
        if let Some(note) = expected_refusal(&person) {
            assert_eq!(command.note.as_deref(), Some(note), "{person:?}");
            assert_eq!(command.cli_session_id, None, "{person:?}");
            assert_eq!(PiAdapter.continue_session(&session_plan, "id"), None);
        } else {
            {
                expected.extend(words(&["--session-id", ID]));
                if let Some(name) = session_name {
                    expected.extend(words(&["--name", name]));
                }
                assert_eq!(command.note, None, "{person:?}");
                assert_eq!(command.cli_session_id.as_deref(), Some(ID), "{person:?}");
                let continued = PiAdapter
                    .continue_session(&session_plan, "id")
                    .expect("continues");
                let mut expected_continue = person.clone();
                expected_continue.extend(words(&["--session-id", "id"]));
                if let Some(name) = session_name {
                    expected_continue.extend(words(&["--name", name]));
                }
                assert_eq!(continued.arguments, expected_continue, "{person:?}");
            }
        }
        assert_eq!(command.arguments, expected, "{person:?}");
    }
}

#[test]
fn a_continue_that_the_command_prevents_gives_the_note_of_the_command_as_its_reason() {
    let refusal = |fixed: &[&str], flags: &[&str]| {
        PiAdapter.continue_refusal(&plan(&words(fixed), &words(flags), None))
    };

    assert_eq!(
        refusal(&["--continue"], &[]).as_deref(),
        Some(OWN_SESSION_NOTE)
    );
    assert_eq!(
        refusal(&[], &["--session=x"]).as_deref(),
        Some(OWN_SESSION_NOTE)
    );
    assert_eq!(refusal(&["--"], &[]).as_deref(), Some(END_OF_OPTIONS_NOTE));
    assert_eq!(refusal(&["--model", "x"], &[]), None);
}

/// The refusal for a start of `version` in a project folder with `home`.
fn instructions_refusal(
    arguments: &[&str],
    version: Option<CliVersion>,
    project: &Path,
    home: &Path,
) -> Option<&'static str> {
    PiAdapter.start_instructions_refusal(&InstructionsStart {
        arguments: &words(arguments),
        working_folder: project,
        environment: &[
            ("HOME".to_owned(), home.display().to_string()),
            ("USERPROFILE".to_owned(), home.display().to_string()),
        ],
        instructions_file: Path::new("/instructions/s.md"),
        version,
    })
}

const NEW_ENOUGH: Option<CliVersion> = Some(CliVersion::new(1, 10, 0));

#[test]
fn the_instructions_need_version_1_10_0_and_a_command_that_takes_office_options() {
    let project = tempfile::tempdir().expect("project");
    let home = tempfile::tempdir().expect("home");
    let refusal = |arguments: &[&str], version| {
        instructions_refusal(arguments, version, project.path(), home.path())
    };

    assert_eq!(refusal(&["--model", "x"], NEW_ENOUGH), None);
    for version in [None, Some(CliVersion::new(1, 9, 0))] {
        assert_eq!(refusal(&[], version), Some(INSTRUCTIONS_VERSION_TOO_OLD));
    }
    for arguments in [&["--continue"][..], &["--session=x"], &["--", "hi"]] {
        assert_eq!(refusal(arguments, NEW_ENOUGH), Some(NO_OFFICE_OPTION));
    }
}

#[test]
fn a_file_of_the_person_with_added_instructions_keeps_the_office_option_away() {
    let folder_with_file = |parts: &[&str]| {
        let root = tempfile::tempdir().expect("root");
        let folder = parts
            .iter()
            .fold(root.path().to_path_buf(), |at, part| at.join(part));
        fs::create_dir_all(&folder).expect("folder");
        fs::write(folder.join("APPEND_SYSTEM.md"), "Mine").expect("file");
        root
    };
    let empty = tempfile::tempdir().expect("empty");
    let project = folder_with_file(&[".pi"]);
    let home = folder_with_file(&[".pi", "agent"]);
    let other = folder_with_file(&[]);
    let other_path = other.path().display().to_string();
    let with_other_folder = ["--agent-dir", other_path.as_str()];

    for (arguments, project, home) in [
        (&[][..], project.path(), empty.path()),
        (&[], empty.path(), home.path()),
        (&with_other_folder, empty.path(), empty.path()),
    ] {
        assert_eq!(
            instructions_refusal(arguments, NEW_ENOUGH, project, home),
            Some(OWN_INSTRUCTIONS_FILE)
        );
    }
}

#[test]
fn a_start_whose_folders_are_unknown_gets_no_office_option() {
    let empty = tempfile::tempdir().expect("empty");

    assert_eq!(
        instructions_refusal(&[], NEW_ENOUGH, &empty.path().join("gone"), empty.path()),
        Some(UNKNOWN_INSTRUCTIONS_FILE)
    );
}
