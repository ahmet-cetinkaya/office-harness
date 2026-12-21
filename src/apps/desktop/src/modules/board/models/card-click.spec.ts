// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  isOpeningClick,
  type CardSelection,
  type Press,
  type Release,
} from "./card-click";

const PRESS: Press = { x: 100, y: 50, isOnCard: true };
const RELEASE: Release = {
  x: 100,
  y: 50,
  isOnCard: true,
  isInActions: false,
  hasDragStarted: false,
};
const NO_SELECTION: CardSelection = { hasTextInCard: false };

describe("isOpeningClick", () => {
  test("a click in place opens", () => {
    expect(isOpeningClick(PRESS, RELEASE, NO_SELECTION)).toBe(true);
  });

  test("a move of 4 pixels opens and a move of 5 does not", () => {
    expect(isOpeningClick(PRESS, { ...RELEASE, x: 104 }, NO_SELECTION)).toBe(
      true,
    );
    expect(isOpeningClick(PRESS, { ...RELEASE, x: 105 }, NO_SELECTION)).toBe(
      false,
    );
  });

  test("a diagonal move counts by its length", () => {
    expect(
      isOpeningClick(PRESS, { ...RELEASE, x: 103, y: 53 }, NO_SELECTION),
    ).toBe(false);
  });

  test("a drag does not open", () => {
    expect(
      isOpeningClick(PRESS, { ...RELEASE, hasDragStarted: true }, NO_SELECTION),
    ).toBe(false);
  });

  test("a selection inside the card does not open", () => {
    expect(isOpeningClick(PRESS, RELEASE, { hasTextInCard: true })).toBe(false);
  });

  test("a click inside the Actions button or its list does not open", () => {
    expect(
      isOpeningClick(PRESS, { ...RELEASE, isInActions: true }, NO_SELECTION),
    ).toBe(false);
  });

  test("a press or a release off the card does not open", () => {
    expect(
      isOpeningClick({ ...PRESS, isOnCard: false }, RELEASE, NO_SELECTION),
    ).toBe(false);
    expect(
      isOpeningClick(PRESS, { ...RELEASE, isOnCard: false }, NO_SELECTION),
    ).toBe(false);
  });
});
