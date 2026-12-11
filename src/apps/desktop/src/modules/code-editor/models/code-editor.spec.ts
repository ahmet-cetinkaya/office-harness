// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  choiceOf,
  CUSTOM_CHOICE,
  editorFolderOf,
  NO_EDITOR_CHOICE,
  programOf,
} from "./code-editor";

describe("the code editor choice", () => {
  test("shows a preset, none, or another program", () => {
    expect(choiceOf("zed")).toBe("zed");
    expect(choiceOf("")).toBe(NO_EDITOR_CHOICE);
    expect(choiceOf("/opt/editor/bin/edit")).toBe(CUSTOM_CHOICE);
  });

  test("stores the preset, or the typed program without edge spaces", () => {
    expect(programOf("code", "ignored")).toBe("code");
    expect(programOf(CUSTOM_CHOICE, "  /opt/edit  ")).toBe("/opt/edit");
    expect(programOf(NO_EDITOR_CHOICE, "")).toBe("");
  });
});

describe("editorFolderOf", () => {
  test("opens the project folder, else the agent's root", () => {
    expect(editorFolderOf("/work/site", "/work/site/.trees/a")).toBe(
      "/work/site",
    );
    expect(editorFolderOf(null, "/work/ada")).toBe("/work/ada");
    expect(editorFolderOf(null, null)).toBeNull();
  });
});
