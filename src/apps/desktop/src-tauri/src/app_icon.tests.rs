// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const STORED_BLOCK_MAX: usize = 65_535;
const TEAL: [u8; 3] = [0x22, 0xAA, 0xA3];

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut low, mut high) = (1u32, 0u32);
    for &byte in bytes {
        low = (low + u32::from(byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

/// A zlib stream of stored (uncompressed) deflate blocks.
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(STORED_BLOCK_MAX).collect();
    for (index, block) in blocks.iter().enumerate() {
        out.push(u8::from(index + 1 == blocks.len()));
        let length = u16::try_from(block.len()).expect("a stored block fits u16");
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

fn chunk(png: &mut Vec<u8>, kind: [u8; 4], body: &[u8]) {
    let length = u32::try_from(body.len()).expect("a chunk fits u32");
    png.extend_from_slice(&length.to_be_bytes());
    let start = png.len();
    png.extend_from_slice(&kind);
    png.extend_from_slice(body);
    let crc = crc32(&png[start..]);
    png.extend_from_slice(&crc.to_be_bytes());
}

/// A one-color square PNG of 1-bit palette pixels, small at any side.
fn square_png(side: u32) -> Vec<u8> {
    let mut png = PNG_SIGNATURE.to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&side.to_be_bytes());
    header.extend_from_slice(&side.to_be_bytes());
    header.extend_from_slice(&[1, 3, 0, 0, 0]);
    chunk(&mut png, *b"IHDR", &header);
    chunk(&mut png, *b"PLTE", &TEAL);
    let row_bytes = usize::try_from(side.div_ceil(8)).expect("a row fits usize") + 1;
    let rows = usize::try_from(side).expect("a side fits usize");
    chunk(&mut png, *b"IDAT", &zlib_stored(&vec![0; row_bytes * rows]));
    chunk(&mut png, *b"IEND", &[]);
    png
}

#[test]
fn takes_a_png_of_the_icon_size() {
    let icon = decode_icon(&square_png(ICON_SIDE)).expect("a 512 px PNG is an icon");
    assert_eq!((icon.width(), icon.height()), (ICON_SIDE, ICON_SIDE));
    assert_eq!(&icon.rgba()[..4], &[TEAL[0], TEAL[1], TEAL[2], 0xFF]);
}

#[test]
fn refuses_a_png_of_another_size() {
    assert_eq!(
        decode_icon(&square_png(64)).err(),
        Some(IconError::WrongSize)
    );
}

#[test]
fn refuses_a_header_that_claims_a_huge_image_before_decoding() {
    let mut huge = square_png(ICON_SIDE);
    huge[16..20].copy_from_slice(&8192u32.to_be_bytes());
    huge[20..24].copy_from_slice(&8192u32.to_be_bytes());
    assert_eq!(decode_icon(&huge).err(), Some(IconError::WrongSize));
}

#[test]
fn refuses_bytes_that_are_not_a_png() {
    assert_eq!(decode_icon(b"GIF89a").err(), Some(IconError::NotPng));
    let mut broken = square_png(ICON_SIDE);
    broken.truncate(40);
    assert_eq!(decode_icon(&broken).err(), Some(IconError::NotPng));
}

#[test]
fn refuses_an_icon_over_the_size_limit_before_decoding() {
    let mut oversized = PNG_SIGNATURE.to_vec();
    oversized.resize(MAX_ICON_BYTES + 1, 0);
    assert_eq!(decode_icon(&oversized).err(), Some(IconError::TooLarge));
}
