// SPDX-License-Identifier: AGPL-3.0-or-later

/** left, top, right, bottom in CSS pixels of the picture. */
export type Box = readonly [number, number, number, number];

export interface NameWish {
  point: number;
  /** The spot of the dot and its radius on the screen. */
  x: number;
  y: number;
  radius: number;
  width: number;
  /** The higher ones take their places first. */
  rank: number;
  /** It shows in any case, over other names if it must. */
  isNeeded: boolean;
}

export interface PlacedName {
  point: number;
  left: number;
  top: number;
  side: number;
}

export const NAME_HEIGHT = 16;
const CELL = 64;
const EDGE = 2;
/** The room that the card of a needed name takes at the sides of its words; above and
 * below it is half of that. */
const CARD_RIM = 6;

/** Knows which parts of the picture are taken, in cells so that it is fast. */
export class TakenBoxes {
  readonly #cells = new Map<string, Box[]>();

  *#cellsOf([left, top, right, bottom]: Box): Generator<string> {
    for (let x = Math.floor(left / CELL); x <= Math.floor(right / CELL); x += 1)
      for (
        let y = Math.floor(top / CELL);
        y <= Math.floor(bottom / CELL);
        y += 1
      )
        yield `${x} ${y}`;
  }

  take(box: Box): void {
    for (const cell of this.#cellsOf(box)) {
      const boxes = this.#cells.get(cell);
      if (boxes === undefined) this.#cells.set(cell, [box]);
      else boxes.push(box);
    }
  }

  isFree(box: Box): boolean {
    for (const cell of this.#cellsOf(box))
      if (this.#cells.get(cell)?.some((other) => isTouching(box, other)))
        return false;
    return true;
  }
}

function isTouching(first: Box, second: Box): boolean {
  return (
    first[0] < second[2] &&
    first[2] > second[0] &&
    first[1] < second[3] &&
    first[3] > second[1]
  );
}

/** Right, left, below, and above the dot. */
function sidesOf({ x, y, radius, width }: NameWish): [number, number][] {
  return [
    [x + radius, y - NAME_HEIGHT / 2],
    [x - radius - width, y - NAME_HEIGHT / 2],
    [x - width / 2, y + radius - 1],
    [x - width / 2, y - radius - NAME_HEIGHT + 1],
  ];
}

/**
 * A place for as many names as fit. A name that showed before stays on its
 * side while that is free, so that it does not jump while the graph moves. A
 * needed name covers other names if it must, and a plate only when each side has
 * one.
 */
export function placeNames(
  wishes: readonly NameWish[],
  taken: TakenBoxes,
  size: { width: number; height: number },
  sideBefore: ReadonlyMap<number, number>,
  plates: readonly Box[] = [],
): PlacedName[] {
  const placed: PlacedName[] = [];
  for (const wish of [...wishes].sort((a, b) => b.rank - a.rank)) {
    const spots = sidesOf(wish);
    const before = sideBefore.get(wish.point);
    const sides = [0, 1, 2, 3].sort(
      (a, b) => Number(b === before) - Number(a === before),
    );
    const isInside = ([left, top]: [number, number]) =>
      left > EDGE &&
      left + wish.width < size.width - EDGE &&
      top > 0 &&
      top + NAME_HEIGHT < size.height;
    const boxOf = ([left, top]: [number, number]): Box => [
      left - EDGE,
      top,
      left + wish.width + EDGE,
      top + NAME_HEIGHT,
    ];
    const free = sides.find(
      (side) => isInside(spots[side]!) && taken.isFree(boxOf(spots[side]!)),
    );
    const platesUnder = (side: number) => {
      const [left, top, right, bottom] = boxOf(spots[side]!);
      const card: Box = [
        left - CARD_RIM,
        top - CARD_RIM / 2,
        right + CARD_RIM,
        bottom + CARD_RIM / 2,
      ];
      return plates.filter((plate) => isTouching(card, plate)).length;
    };
    const neededSide = () =>
      sides
        .filter((other) => isInside(spots[other]!))
        .sort((a, b) => platesUnder(a) - platesUnder(b))[0] ?? 0;
    const side = free ?? (wish.isNeeded ? neededSide() : undefined);
    if (side === undefined) continue;
    const [left, top] = spots[side]!;
    taken.take(boxOf(spots[side]!));
    placed.push({ point: wish.point, left, top, side });
  }
  return placed;
}
