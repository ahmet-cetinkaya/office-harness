// SPDX-License-Identifier: AGPL-3.0-or-later

/** The office setting that names the code editor program (0043). */
export const CODE_EDITOR_KEY = "code_editor";
/** The value of the choice that lets the person type a program. */
export const CUSTOM_CHOICE = "custom";
/** The value of the choice that sets no editor. */
export const NO_EDITOR_CHOICE = "";

export const CODE_EDITOR_HELP_TEXT =
  "Open with editor in the Files view runs this program with the project folder as its only argument. Type a program name on your PATH or a full path to the program, without arguments.";
export const EDITOR_NOT_SET_TEXT =
  "Choose a code editor in Settings to open this folder.";

export interface EditorChoice {
  value: string;
  label: string;
}

/** Common editors and the program that each one puts on the PATH. */
export const EDITOR_PRESETS: readonly EditorChoice[] = [
  { value: "code", label: "Visual Studio Code (code)" },
  { value: "codium", label: "VSCodium (codium)" },
  { value: "cursor", label: "Cursor (cursor)" },
  { value: "zed", label: "Zed (zed)" },
  { value: "subl", label: "Sublime Text (subl)" },
];

export const EDITOR_CHOICES: readonly EditorChoice[] = [
  { value: NO_EDITOR_CHOICE, label: "None" },
  ...EDITOR_PRESETS,
  { value: CUSTOM_CHOICE, label: "Another program" },
];

/** The choice that shows a stored program: its preset, none, or custom. */
export function choiceOf(program: string): string {
  if (program === NO_EDITOR_CHOICE) return NO_EDITOR_CHOICE;
  const preset = EDITOR_PRESETS.find((choice) => choice.value === program);
  return preset?.value ?? CUSTOM_CHOICE;
}

/** The program to store for a choice and the typed custom text. */
export function programOf(choice: string, customText: string): string {
  return choice === CUSTOM_CHOICE ? customText.trim() : choice;
}

/** The folder that Open with editor opens: the project's, else the agent's root. */
export function editorFolderOf(
  projectFolder: string | null,
  root: string | null,
): string | null {
  return projectFolder ?? root;
}
