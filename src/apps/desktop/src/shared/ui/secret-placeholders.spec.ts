// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { secretPlaceholderText } from "./secret-placeholders";

describe("secretPlaceholderText", () => {
  test("a text with no placeholder says nothing", () => {
    expect(secretPlaceholderText("")).toBeNull();
    expect(secretPlaceholderText("[secret lower] [secret ]")).toBeNull();
  });

  test("one placeholder is named once", () => {
    expect(secretPlaceholderText("[secret API_KEY] or [secret API_KEY]")).toBe(
      "[secret API_KEY] stands for a stored secret. The agent does not get its value.",
    );
  });

  test("several placeholders are each named", () => {
    expect(secretPlaceholderText("[secret A] [secret B_2] [secret C]")).toBe(
      "[secret A], [secret B_2] and [secret C] stand for stored secrets. The agent does not get their values.",
    );
  });
});
