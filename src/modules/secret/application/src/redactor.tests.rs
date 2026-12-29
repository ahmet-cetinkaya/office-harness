// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const FIRST: &str = "first-marker-value";
const SECOND: &str = "second-marker-value-long";

fn redactor(values: &[(&str, &str)]) -> SecretRedactor {
    let redactor = SecretRedactor::new();
    redactor.replace_all(
        &values
            .iter()
            .map(|(name, value)| {
                (
                    SecretName::parse(name).expect("name"),
                    SecretValue::parse((*value).to_owned()).expect("value"),
                )
            })
            .collect::<Vec<_>>(),
    );
    redactor
}

fn pushed(stream: &mut dyn StreamRedactor, chunks: &[&str]) -> String {
    let mut output = Vec::new();
    for chunk in chunks {
        output.extend(stream.push(chunk.as_bytes()));
    }
    output.extend(stream.finish());
    String::from_utf8(output).expect("utf-8")
}

#[test]
fn a_value_in_text_becomes_its_placeholder_and_other_text_is_unchanged() {
    let redactor = redactor(&[("API_KEY", FIRST), ("OTHER_KEY", SECOND)]);

    assert_eq!(
        redactor.redact_text(&format!("a {FIRST} b {SECOND} c {FIRST}")),
        "a [secret API_KEY] b [secret OTHER_KEY] c [secret API_KEY]"
    );
    assert_eq!(redactor.redact_text("nothing here"), "nothing here");
    assert_eq!(redactor.redact_text(""), "");
}

#[test]
fn a_value_that_holds_another_is_replaced_whole() {
    let redactor = redactor(&[("SHORT_KEY", "abcdefgh"), ("LONG_KEY", "abcdefgh-and-more")]);

    assert_eq!(
        redactor.redact_text("x abcdefgh-and-more y"),
        "x [secret LONG_KEY] y"
    );
}

#[test]
fn a_value_split_across_two_or_three_chunks_is_still_replaced() {
    let redactor = redactor(&[("API_KEY", FIRST)]);
    let (left, right) = FIRST.split_at(7);
    let (middle_a, middle_b) = FIRST.split_at(4);

    assert_eq!(
        pushed(
            &mut *redactor.stream(),
            &[&format!("before {left}"), &format!("{right} after")]
        ),
        "before [secret API_KEY] after"
    );
    assert_eq!(
        pushed(
            &mut *redactor.stream(),
            &[
                middle_a,
                &middle_b[..4],
                &format!("{} done", &middle_b[4..])
            ]
        ),
        "[secret API_KEY] done"
    );
}

#[test]
fn the_start_of_a_value_that_never_finishes_comes_out_at_the_end() {
    let redactor = redactor(&[("API_KEY", FIRST)]);
    let mut stream = redactor.stream();

    let held = stream.push(b"text first-mark");
    assert_eq!(held, b"text ");
    assert_eq!(stream.finish(), b"first-mark");
}

#[test]
fn output_without_a_value_passes_through_and_a_change_applies_to_the_next_chunk() {
    let redactor = SecretRedactor::new();
    let mut stream = redactor.stream();
    assert_eq!(
        stream.push(b"plain \x1b[31m bytes \xff"),
        b"plain \x1b[31m bytes \xff"
    );
    assert!(redactor.knows_no_value());

    redactor.replace_all(&[(
        SecretName::parse("API_KEY").expect("name"),
        SecretValue::parse(FIRST.to_owned()).expect("value"),
    )]);

    assert!(!redactor.knows_no_value());
    assert_eq!(
        pushed(&mut *stream, &[&format!("now {FIRST}")]),
        "now [secret API_KEY]"
    );
}

#[test]
fn a_deleted_value_is_no_longer_replaced() {
    let redactor = redactor(&[("API_KEY", FIRST)]);
    redactor.replace_all(&[]);

    assert_eq!(redactor.redact_text(FIRST), FIRST);
}

#[test]
fn a_cut_text_loses_the_tail_that_begins_a_value_and_keeps_the_rest() {
    let redactor = redactor(&[("API_KEY", FIRST)]);
    let cut = format!("curl -H x {}", &FIRST[..9]);

    assert_eq!(redactor.redact_cut_text(&cut), "curl -H x ");
    assert_eq!(
        redactor.redact_cut_text(&format!("curl {FIRST}")),
        "curl [secret API_KEY]"
    );
    assert_eq!(redactor.redact_cut_text("curl plain"), "curl plain");
}

const NESTING: [(&str, &str); 2] = [("DB_PASSWORD", "zq8Lm2kd9x"), ("SITE_KEY", "PASSWORD")];

#[test]
fn a_second_replacement_changes_nothing() {
    let redactor = redactor(&NESTING);
    let once = redactor.redact_text("use zq8Lm2kd9x and PASSWORD");

    assert_eq!(once, "use [secret DB_PASSWORD] and [secret SITE_KEY]");
    assert_eq!(redactor.redact_text(&once), once);
}

#[test]
fn a_value_that_only_looks_like_it_stands_in_a_placeholder_is_replaced() {
    let redactor = redactor(&NESTING);

    assert_eq!(
        redactor.redact_text("[secret MY_PASSWORD]"),
        "[secret MY_[secret SITE_KEY]]",
        "no secret has this name"
    );
}

#[test]
fn a_value_that_crosses_the_edge_of_a_placeholder_is_replaced() {
    let after = redactor(&[("DB_PASSWORD", "zq8Lm2kd9x"), ("SITE_KEY", "PASSWORD]xyz")]);
    let before = redactor(&[("DB_PASSWORD", "zq8Lm2kd9x"), ("SITE_KEY", "xyz[secret")]);

    assert_eq!(
        after.redact_text("[secret DB_PASSWORD]xyz"),
        "[secret DB_[secret SITE_KEY]"
    );
    assert_eq!(
        before.redact_text("xyz[secret DB_PASSWORD]"),
        "[secret SITE_KEY] DB_PASSWORD]"
    );
}

#[test]
fn a_placeholder_split_across_chunks_at_any_place_stays() {
    let redactor = redactor(&[
        ("DB_PASSWORD", "zq8Lm2kd9x"),
        ("SITE_KEY", "PASSWORD"),
        ("EDGE_KEY", "PASSWORD]xyz"),
    ]);
    let text = "a [secret DB_PASSWORD] b";

    for cut in 0..=text.len() {
        let (left, right) = text.split_at(cut);
        assert_eq!(
            pushed(&mut *redactor.stream(), &[left, right]),
            text,
            "cut at {cut}"
        );
    }
    assert_eq!(
        pushed(
            &mut *redactor.stream(),
            &["a [secret DB_PASSWORD]", "xyz b"]
        ),
        "a [secret DB_[secret EDGE_KEY] b"
    );
}

#[test]
fn a_terminal_sequence_that_ends_a_chunk_comes_out_whole() {
    let redactor = redactor(&NESTING);
    let mut stream = redactor.stream();

    assert_eq!(stream.push(b"red \x1b["), b"red \x1b");
    assert_eq!(stream.push(b"31m"), b"[31m");
    assert_eq!(stream.push(b"end ["), b"end ");
    assert_eq!(stream.finish(), b"[");
}

#[test]
fn a_cut_text_keeps_the_start_of_a_placeholder() {
    let redactor = redactor(&NESTING);

    assert_eq!(redactor.redact_cut_text("run ["), "run [");
    assert_eq!(redactor.redact_cut_text("run [secr"), "run [secr");
    assert_eq!(redactor.redact_cut_text("run zq8Lm"), "run ");
}

#[test]
fn a_snapshot_keeps_a_value_that_is_forgotten_later() {
    let redactor = redactor(&[("API_KEY", FIRST)]);
    let snapshot = redactor.snapshot().expect("snapshot");
    redactor.replace_all(&[]);

    assert_eq!(snapshot.redact_text(FIRST), "[secret API_KEY]");
    assert_eq!(redactor.redact_text(FIRST), FIRST);
}

#[test]
fn an_added_value_is_replaced_until_the_redactor_goes_back() {
    let redactor = redactor(&[("API_KEY", FIRST)]);
    let name = SecretName::parse("API_KEY").expect("name");
    let value = SecretValue::parse(SECOND.to_owned()).expect("value");

    let before = redactor.also_know([(&name, &value)].into_iter());

    let both = format!("{FIRST} {SECOND}");
    assert_eq!(
        redactor.redact_text(&both),
        "[secret API_KEY] [secret API_KEY]"
    );
    redactor.go_back_to(before);
    assert_eq!(
        redactor.redact_text(&both),
        format!("[secret API_KEY] {SECOND}")
    );
}

/// The scan as it was before it looked at the first byte: every pattern is
/// compared at every byte.
fn comparing_all_patterns(redactor: &SecretRedactor) -> PatternSet {
    let longest_first = current(&redactor.patterns).longest_first.clone();
    PatternSet {
        starting_with: vec![longest_first.clone(); 256],
        longest_first,
    }
}

/// Values that share a first byte, hold or overlap each other, are part of a
/// placeholder or cross its edge, and have characters of several bytes.
#[test]
fn the_look_at_the_first_byte_changes_no_result() {
    let redactor = redactor(&[
        ("SHORT_KEY", "abcdefgh"),
        ("LONG_KEY", "abcdefgh-and-more"),
        ("OVERLAP_KEY", "efgh-and-xyz"),
        ("SAME_BYTE", "axxxxxxx"),
        ("NAME_KEY", "SHORT_KEY"),
        ("EDGE_KEY", "HORT_KEY]abc"),
        ("WIDE_KEY", "\u{15f}ifre-de\u{11f}eri"),
        ("WIDE_TOO", "\u{15f}\u{f6}yle-de\u{11f}er"),
        ("BRACKET_KEY", "[secret SHO"),
    ]);
    let known = current(&redactor.patterns);
    let all = comparing_all_patterns(&redactor);
    let parts = [
        "abcdefgh",
        "-and-more",
        "abcd",
        "efgh-and-xyz",
        "axxxxxxx",
        "a",
        "\u{15f}ifre-de\u{11f}eri",
        "\u{15f}\u{f6}yle-de",
        "\u{11f}er",
        "\u{15e}",
        "[secret SHORT_KEY]",
        "[secret ",
        "SHORT_KEY",
        "]",
        " plain ",
    ];

    for first in parts {
        for second in parts {
            for third in parts {
                let text = format!("{first}{second}{third}");
                for end in [InputEnd::Whole, InputEnd::Continues, InputEnd::Cut] {
                    assert_eq!(
                        scan(&known, text.as_bytes(), end),
                        scan(&all, text.as_bytes(), end),
                        "{text}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_value_with_the_first_byte_of_another_and_one_at_the_end_are_replaced() {
    let redactor = redactor(&[
        ("ONE_KEY", "same-start-1"),
        ("TWO_KEY", "same-start-22"),
        ("WIDE_KEY", "\u{15f}ifre-de\u{11f}eri"),
    ]);

    assert_eq!(
        redactor.redact_text("same-start-22 same-start-1 same-start \u{15f}ifre-de\u{11f}eri"),
        "[secret TWO_KEY] [secret ONE_KEY] same-start [secret WIDE_KEY]"
    );
}
