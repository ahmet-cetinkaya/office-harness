// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn file_reference(path: &str, first: u32, last: u32) -> FileReference {
    FileReference {
        path: path.to_owned(),
        side: ReferenceSide::New,
        source: ReferenceSource::File,
        first,
        last,
        note: None,
        commit: None,
    }
}

fn old_reference(source: ReferenceSource) -> FileReference {
    FileReference {
        side: ReferenceSide::Old,
        source,
        commit: Some(COMMIT.to_owned()),
        ..file_reference("src/a.rs", 3, 5)
    }
}

fn build(form: ReferenceForm, references: &[FileReference]) -> Result<String, MessageRefusal> {
    references_message(form, None, references, "main")
}

#[test]
fn the_at_form_writes_a_range_and_one_line() {
    let line = build(
        ReferenceForm::At,
        &[
            file_reference("src/a.rs", 10, 20),
            file_reference("b.md", 7, 7),
        ],
    )
    .expect("a message");
    assert_eq!(line, "References: @src/a.rs#L10-20; @b.md#L7");
}

#[test]
fn the_colon_form_writes_a_range_and_one_line() {
    let line = build(
        ReferenceForm::Colon,
        &[
            file_reference("src/a.rs", 10, 20),
            file_reference("b.md", 7, 7),
        ],
    )
    .expect("a message");
    assert_eq!(line, "References: src/a.rs:10-20; b.md:7");
}

#[test]
fn a_new_side_reference_of_a_diff_reads_as_a_file_reference() {
    let mut reference = file_reference("src/a.rs", 1, 2);
    reference.source = ReferenceSource::SinceLastCommit;
    let line = build(ReferenceForm::At, &[reference]).expect("a message");
    assert_eq!(line, "References: @src/a.rs#L1-2");
}

#[test]
fn an_old_side_reference_names_the_last_commit_in_every_form() {
    for form in [ReferenceForm::At, ReferenceForm::Colon] {
        let line =
            build(form, &[old_reference(ReferenceSource::SinceLastCommit)]).expect("a message");
        assert_eq!(
            line,
            "References: src/a.rs:3-5 (old side, last commit 0123456)"
        );
    }
}

#[test]
fn an_old_side_reference_names_the_merge_base_in_every_form() {
    for form in [ReferenceForm::At, ReferenceForm::Colon] {
        let line = build(form, &[old_reference(ReferenceSource::AgainstBase)]).expect("a message");
        assert_eq!(
            line,
            "References: src/a.rs:3-5 (old side, merge base of main 0123456)"
        );
    }
}

#[test]
fn a_one_line_old_side_reference_has_no_range() {
    let mut reference = old_reference(ReferenceSource::SinceLastCommit);
    reference.last = reference.first;
    let line = build(ReferenceForm::Colon, &[reference]).expect("a message");
    assert_eq!(
        line,
        "References: src/a.rs:3 (old side, last commit 0123456)"
    );
}

#[test]
fn a_note_follows_its_reference_and_the_message_leads() {
    let mut reference = file_reference("a.rs", 1, 1);
    reference.note = Some("why is this here".to_owned());
    let line = references_message(
        ReferenceForm::At,
        Some("Please look"),
        &[reference, file_reference("b.rs", 2, 3)],
        "main",
    )
    .expect("a message");
    assert_eq!(
        line,
        "Please look References: @a.rs#L1 note: why is this here; @b.rs#L2-3"
    );
}

#[test]
fn a_path_with_a_space_a_quote_or_a_non_ascii_letter_is_quoted_without_at() {
    let line = build(
        ReferenceForm::At,
        &[
            file_reference("my docs/a b.rs", 1, 2),
            file_reference("say\"hi\".rs", 3, 3),
            file_reference("caf\u{e9}.rs", 4, 4),
        ],
    )
    .expect("a message");
    assert_eq!(
        line,
        "References: \"my docs/a b.rs\":1-2; \"say\\\"hi\\\".rs\":3; \"caf\u{e9}.rs\":4"
    );
}

#[test]
fn a_quoted_old_side_path_keeps_its_old_side_words() {
    let mut reference = old_reference(ReferenceSource::SinceLastCommit);
    reference.path = "a b.rs".to_owned();
    let line = build(ReferenceForm::Colon, &[reference]).expect("a message");
    assert_eq!(
        line,
        "References: \"a b.rs\":3-5 (old side, last commit 0123456)"
    );
}

#[test]
fn a_bidi_character_shows_in_visible_form_in_path_note_and_message() {
    let mut reference = file_reference("a\u{202e}b.rs", 1, 1);
    reference.note = Some("n\u{2066}ote".to_owned());
    let line = references_message(ReferenceForm::At, Some("m\u{202a}sg"), &[reference], "main")
        .expect("a message");
    assert_eq!(
        line,
        "m\\u202Asg References: \"a\\u202Eb.rs\":1 note: n\\u2066ote"
    );
    assert!(!line.chars().any(|c| ('\u{202a}'..='\u{202e}').contains(&c)));
}

#[test]
fn the_output_holds_no_line_text() {
    let line = build(ReferenceForm::At, &[file_reference("secret.rs", 1, 3)]).expect("a message");
    assert_eq!(line, "References: @secret.rs#L1-3");
}

#[test]
fn a_message_of_the_limit_passes_and_one_more_is_refused() {
    let lead = format!("{LEAD_IN} @a.rs#L1");
    let filler = MESSAGE_MAX_CHARS - lead.chars().count() - 1;
    let fits = "x".repeat(filler);
    let line = references_message(
        ReferenceForm::At,
        Some(&fits),
        &[file_reference("a.rs", 1, 1)],
        "main",
    )
    .expect("a message at the limit");
    assert_eq!(line.chars().count(), MESSAGE_MAX_CHARS);

    let over = "x".repeat(filler + 1);
    let refusal = references_message(
        ReferenceForm::At,
        Some(&over),
        &[file_reference("a.rs", 1, 1)],
        "main",
    )
    .expect_err("one over");
    assert_eq!(refusal, MessageRefusal::TooLong { over: 1 });
    assert_eq!(refusal.to_string(), "The message is 1 character too long.");
}

#[test]
fn a_longer_overflow_counts_its_characters() {
    let over = "x".repeat(MESSAGE_MAX_CHARS);
    let refusal = references_message(
        ReferenceForm::At,
        Some(&over),
        &[file_reference("a.rs", 1, 1)],
        "main",
    )
    .expect_err("too long");
    assert!(refusal.to_string().ends_with("characters too long."));
}

#[test]
fn a_note_with_a_line_feed_is_refused_with_its_index() {
    let mut broken = file_reference("b.rs", 1, 1);
    broken.note = Some("one\ntwo".to_owned());
    let refusal =
        build(ReferenceForm::At, &[file_reference("a.rs", 1, 1), broken]).expect_err("refused");
    assert_eq!(refusal, MessageRefusal::NoteHasControl { index: 1 });
    assert_eq!(
        refusal.to_string(),
        "The note of reference 2 holds a control character."
    );
}

#[test]
fn a_path_or_a_message_with_a_control_character_is_refused() {
    assert_eq!(
        build(ReferenceForm::At, &[file_reference("a\nb.rs", 1, 1)]),
        Err(MessageRefusal::PathHasControl { index: 0 })
    );
    assert_eq!(
        references_message(
            ReferenceForm::At,
            Some("two\nlines"),
            &[file_reference("a.rs", 1, 1)],
            "main"
        ),
        Err(MessageRefusal::MessageHasControl)
    );
}

fn with_message(message: &str) -> Result<String, MessageRefusal> {
    references_message(
        ReferenceForm::At,
        Some(message),
        &[file_reference("a.rs", 1, 1)],
        "main",
    )
}

#[test]
fn a_message_that_starts_with_a_mode_switch_character_is_refused() {
    for message in ["!ls", "/clear", "#note", "  \t!ls"] {
        let refusal = with_message(message).expect_err(message);
        assert_eq!(refusal, MessageRefusal::MessageStartsWithModeSwitch);
        assert_eq!(
            refusal.to_string(),
            "The message cannot start with !, / or #."
        );
    }
}

#[test]
fn a_character_that_shows_nothing_does_not_hide_a_mode_switch_character() {
    for message in ["\u{FEFF}/clear", "\u{200B}!ls", " \u{FEFF} \u{2060}#note"] {
        let refusal = with_message(message).expect_err(message);
        assert_eq!(refusal, MessageRefusal::MessageStartsWithModeSwitch);
    }
    assert!(with_message("\u{FEFF}hello /clear").is_ok());
}

#[test]
fn a_mode_switch_character_inside_the_message_is_fine() {
    for message in ["hello !ls", "see a/b", "issue #4", "wow!"] {
        assert!(with_message(message).is_ok(), "{message}");
    }
}

#[test]
fn a_reference_that_cannot_be_named_is_refused_with_its_index() {
    let mut no_commit = old_reference(ReferenceSource::SinceLastCommit);
    no_commit.commit = None;
    let mut old_file = old_reference(ReferenceSource::File);
    old_file.commit = Some(COMMIT.to_owned());
    let backwards = file_reference("a.rs", 5, 4);
    let zero = file_reference("a.rs", 0, 1);
    for broken in [no_commit, old_file, backwards, zero] {
        assert_eq!(
            build(ReferenceForm::At, &[broken]),
            Err(MessageRefusal::InvalidReference { index: 0 })
        );
    }
}

#[test]
fn no_references_is_refused() {
    assert_eq!(
        build(ReferenceForm::At, &[]),
        Err(MessageRefusal::NoReferences)
    );
}

#[test]
fn only_claude_code_reads_the_at_form() {
    assert_eq!(ReferenceForm::for_program("claude"), ReferenceForm::At);
    assert_eq!(
        ReferenceForm::for_program("/usr/bin/Claude.exe"),
        ReferenceForm::At
    );
    for program in ["codex", "gemini", "opencode", "pi", ""] {
        assert_eq!(ReferenceForm::for_program(program), ReferenceForm::Colon);
    }
}

#[test]
fn an_empty_message_and_an_empty_note_are_left_out() {
    let mut reference = file_reference("a.rs", 1, 1);
    reference.note = Some("  ".to_owned());
    let line =
        references_message(ReferenceForm::At, Some(" "), &[reference], "main").expect("a message");
    assert_eq!(line, "References: @a.rs#L1");
}
