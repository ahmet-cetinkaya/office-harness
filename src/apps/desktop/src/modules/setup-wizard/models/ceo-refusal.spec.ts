// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { isFolderRefusal } from "./ceo-refusal";

test.each([
  ["working folder must be an absolute path", true],
  ["an agent needs a working folder or a project", true],
  ['the working folder "/no" is not a folder that exists', true],
  ["name Folder is already used", false],
  ["name working folder is already used", false],
  ["name must not be empty", false],
])("%s is about the folder: %p", (message, isAboutFolder) => {
  expect(isFolderRefusal(message)).toBe(isAboutFolder);
});
