// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::io;

use super::*;

const LIMIT: usize = 1_048_576;

#[test]
fn a_text_of_one_byte_and_of_one_mib_passes() {
    assert_eq!(text_of(&b"a"[..]), Ok("a".to_owned()));
    assert_eq!(
        text_of(&vec![b'a'; LIMIT][..]).map(|text| text.len()),
        Ok(LIMIT)
    );
}

#[test]
fn each_content_rule_has_its_reason() {
    assert_eq!(text_of(&b""[..]), Err("the document is empty"));
    assert_eq!(
        text_of(&vec![b'a'; LIMIT + 1][..]),
        Err("the document is larger than 1 MiB")
    );
    for content in [&b"a\0b"[..], b"\xff\xfe", b"caf\xc3"] {
        assert_eq!(
            text_of(content),
            Err("the document is not a UTF-8 text file"),
            "{content:?}"
        );
    }
}

/// Fails the test when more is read than one byte over the limit.
struct Endless(usize);

impl Read for Endless {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0 += buffer.len();
        assert!(self.0 <= LIMIT + 1, "read past the limit");
        buffer.fill(b'a');
        Ok(buffer.len())
    }
}

#[test]
fn no_more_than_one_byte_over_the_limit_is_read() {
    assert_eq!(
        text_of(Endless(0)),
        Err("the document is larger than 1 MiB")
    );
}

struct Broken;

impl Read for Broken {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("gone"))
    }
}

#[test]
fn a_file_that_cannot_be_read_to_its_end_is_not_kept() {
    assert_eq!(
        text_of(Broken),
        Err("the office could not keep the document")
    );
}

#[test]
fn ten_refusals_in_a_minute_stop_that_agent_only_until_the_oldest_is_a_minute_old() {
    let refusals = RecentRefusals::default();
    let agent = AgentId::from_u128(1);
    let start = Instant::now();
    for second in 0..9 {
        refusals.add(agent, start + Duration::from_secs(second));
    }
    let last = start + Duration::from_secs(9);
    assert!(!refusals.are_too_many(agent, last));
    refusals.add(agent, last);

    assert!(refusals.are_too_many(agent, last));
    assert!(!refusals.are_too_many(AgentId::from_u128(2), last));
    assert!(refusals.are_too_many(agent, start + Duration::from_millis(59_999)));
    assert!(!refusals.are_too_many(agent, start + REFUSAL_WINDOW));
}
