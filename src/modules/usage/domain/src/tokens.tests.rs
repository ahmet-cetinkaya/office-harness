// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn counted_is_input_output_and_cache_write_without_cache_read() {
    let counts = TokenCounts {
        input: 1,
        output: 20,
        cache_write: 300,
        cache_read: 4_000,
    };

    assert_eq!(counts.counted(), 321);
    assert_eq!(counts.of(TokenKind::CacheRead), 4_000);
}

#[test]
fn counted_saturates_instead_of_wrapping() {
    let counts = TokenCounts {
        input: u64::MAX,
        output: 1,
        ..TokenCounts::default()
    };

    assert_eq!(counts.counted(), u64::MAX);
}
