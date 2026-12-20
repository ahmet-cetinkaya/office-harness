// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io::{self, Write};

use super::*;

/// A long paste: more than four times what one write may take.
const LONG_INPUT_BYTES: usize = 4 * 1024 + 300;

/// Keeps each write apart, so a test sees how the input was split.
#[derive(Default)]
struct RecordedWrites {
    writes: Vec<Vec<u8>>,
}

impl Write for RecordedWrites {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes.push(bytes.to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn long_input() -> Vec<u8> {
    (0..LONG_INPUT_BYTES)
        .map(|index| u8::try_from(index % 251).expect("byte"))
        .collect()
}

#[test]
fn a_long_input_is_written_in_small_chunks_that_join_to_the_input() {
    let input = long_input();
    let mut recorded = RecordedWrites::default();
    let mut pauses = 0;

    write_in_chunks(&mut recorded, &input, || pauses += 1).expect("written");

    assert!(
        recorded.writes.len() > 1,
        "{} writes",
        recorded.writes.len()
    );
    assert!(
        recorded
            .writes
            .iter()
            .all(|write| write.len() <= INPUT_CHUNK_BYTES)
    );
    assert_eq!(recorded.writes.concat(), input);
    assert_eq!(pauses, recorded.writes.len() - 1);
}

#[test]
fn a_short_input_is_one_write_with_no_pause() {
    let mut recorded = RecordedWrites::default();
    let mut pauses = 0;

    write_in_chunks(&mut recorded, b"\r", || pauses += 1).expect("written");

    assert_eq!(recorded.writes, [b"\r".to_vec()]);
    assert_eq!(pauses, 0);
}
