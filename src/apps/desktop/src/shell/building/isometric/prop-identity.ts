// SPDX-License-Identifier: AGPL-3.0-or-later

/*
 * The seeded helpers of 0064/D1: 32-bit FNV-1a over UTF-8 and mulberry32.
 * The same text always gives the same number, in any session on any machine.
 */

const FNV_OFFSET = 0x811c9dc5;
const FNV_PRIME = 0x01000193;
const MULBERRY_STEP = 0x6d2b79f5;
const UINT32_RANGE = 4_294_967_296;
const TEXT_ENCODER = new TextEncoder();

/** The 32-bit FNV-1a hash of the UTF-8 bytes of `text`, as an unsigned number. */
export function hashText(text: string): number {
  let hash = FNV_OFFSET;
  for (const byte of TEXT_ENCODER.encode(text)) {
    hash = Math.imul(hash ^ byte, FNV_PRIME) >>> 0;
  }
  return hash;
}

/** A mulberry32 generator: each call returns the next number in [0, 1). */
export function seededPicker(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + MULBERRY_STEP) >>> 0;
    let mixed = Math.imul(state ^ (state >>> 15), state | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / UINT32_RANGE;
  };
}
