// SPDX-License-Identifier: AGPL-3.0-or-later

/** What the formatting toolbar of the markdown editor does (0090/FR-014). */
export type EditorAction =
  | "bold"
  | "italic"
  | "strikethrough"
  | "code"
  | "link"
  | "heading1"
  | "heading2"
  | "heading3"
  | "bulletList"
  | "orderedList"
  | "taskList"
  | "quote"
  | "codeBlock";

export interface EditorActionInfo {
  action: EditorAction;
  label: string;
  /** The key in the form of the editor's keymap; `Mod` is Ctrl, or Cmd on
   * macOS. */
  key: string;
}

export const EDITOR_ACTIONS: readonly EditorActionInfo[] = [
  { action: "bold", label: "Bold", key: "Mod-b" },
  { action: "italic", label: "Italic", key: "Mod-i" },
  { action: "strikethrough", label: "Strikethrough", key: "Mod-Alt-x" },
  { action: "code", label: "Inline code", key: "Mod-e" },
  { action: "link", label: "Link", key: "Mod-k" },
  // The name holds the sign on the button, so a person can say what they see.
  { action: "heading1", label: "H1 heading", key: "Mod-Alt-1" },
  { action: "heading2", label: "H2 heading", key: "Mod-Alt-2" },
  { action: "heading3", label: "H3 heading", key: "Mod-Alt-3" },
  { action: "bulletList", label: "Bullet list", key: "Mod-Alt-8" },
  { action: "orderedList", label: "Numbered list", key: "Mod-Alt-7" },
  { action: "taskList", label: "Task list", key: "Mod-Alt-9" },
  { action: "quote", label: "Quote", key: "Mod-Shift-b" },
  { action: "codeBlock", label: "Code block", key: "Mod-Alt-c" },
];

function keyParts(key: string, modifier: string): string {
  return key
    .split("-")
    .map((part) => {
      if (part === "Mod") return modifier;
      return part.length === 1 ? part.toUpperCase() : part;
    })
    .join("+");
}

/** The key as the person reads it, such as "Ctrl+Alt+1". */
export const shownKey = (key: string, isMac: boolean): string =>
  keyParts(key, isMac ? "Cmd" : "Ctrl");

/** The key as `aria-keyshortcuts` names it. */
export const ariaKey = (key: string, isMac: boolean): string =>
  keyParts(key, isMac ? "Meta" : "Control");
