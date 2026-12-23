// SPDX-License-Identifier: AGPL-3.0-or-later

const QUOTE = '"';
const ESCAPE = "\\";
const WHITE_SPACE = /\p{White_Space}/u;

/** One word of a command line and where it stands in the typed text. */
export interface CommandWord {
  /** The word as the program gets it, without its quotation marks. */
  text: string;
  start: number;
  end: number;
  /** For each character of `text`, its position in the typed text. */
  positions: number[];
}

/**
 * Splits a typed text as the server splits a command (`split_command`), or
 * gives null when a quotation mark is never closed.
 */
export function commandWords(typed: string): CommandWord[] | null {
  const words: CommandWord[] = [];
  let word: CommandWord | null = null;
  let isQuoted = false;
  let index = 0;

  const openWord = (): CommandWord =>
    (word ??= { text: "", start: index, end: index, positions: [] });
  const take = (character: string, position: number): void => {
    const open = openWord();
    open.text += character;
    open.positions.push(position);
  };

  while (index < typed.length) {
    const character = typed[index];
    if (character === ESCAPE) {
      openWord();
      index = takeEscapes(typed, index, take);
    } else if (character === QUOTE) {
      openWord();
      isQuoted = !isQuoted;
      index += 1;
    } else if (WHITE_SPACE.test(character) && !isQuoted) {
      if (word !== null) words.push(closed(word, index));
      word = null;
      index += 1;
    } else {
      take(character, index);
      index += 1;
    }
  }
  if (isQuoted) return null;
  if (word !== null) words.push(closed(word, index));
  return words;
}

function closed(word: CommandWord, end: number): CommandWord {
  return { ...word, end };
}

/**
 * Takes a run of backslashes. Before a quotation mark each pair stands for
 * one, and an odd one makes the mark a part of the word.
 */
function takeEscapes(
  typed: string,
  start: number,
  take: (character: string, position: number) => void,
): number {
  let end = start;
  while (typed[end] === ESCAPE) end += 1;
  const count = end - start;
  if (typed[end] !== QUOTE) {
    for (let position = start; position < end; position += 1)
      take(ESCAPE, position);
    return end;
  }
  for (let pair = 0; pair < Math.floor(count / 2); pair += 1)
    take(ESCAPE, start + pair * 2 + 1);
  if (count % 2 === 0) return end;
  take(QUOTE, end);
  return end + 1;
}
