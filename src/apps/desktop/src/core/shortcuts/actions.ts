// SPDX-License-Identifier: AGPL-3.0-or-later

/** The agent positions that have a direct shortcut: the first nine. */
const AGENT_POSITIONS = [1, 2, 3, 4, 5, 6, 7, 8, 9];

export type ShortcutKind =
  "focus" | "region" | "agent" | "switcher" | "jump" | "office_hold";

/** One thing the app does on a key, with its default keys on each OS. */
export interface ShortcutAction {
  /** The key of the action in the `app_shortcuts` setting. */
  id: string;
  /** What the action does, as the person reads it. */
  title: string;
  kind: ShortcutKind;
  /** The agent position, or the region direction (1 or -1), else null. */
  position: number | null;
  /**
   * True when the key leaves a focused terminal for the app instead of
   * reaching the CLI. The region keys stay with the terminal (0033/PB-1).
   */
  leavesTerminal: boolean;
  defaultKeys: { mac: string; other: string };
}

function agentAction(position: number): ShortcutAction {
  return {
    id: `agent_${position}`,
    title: `Open agent ${position}`,
    kind: "agent",
    position,
    leavesTerminal: true,
    defaultKeys: { mac: `Cmd+${position}`, other: `Alt+${position}` },
  };
}

/**
 * Every app shortcut, in priority order: when two actions hold the same
 * keys, the earlier one keeps them. The focus shortcut is first, because a
 * terminal must always have a way out.
 */
export const SHORTCUT_ACTIONS: readonly ShortcutAction[] = [
  {
    id: "focus",
    title: "Leave the terminal",
    kind: "focus",
    position: null,
    leavesTerminal: true,
    defaultKeys: { mac: "Cmd+0", other: "Alt+0" },
  },
  {
    id: "region_next",
    title: "Next region",
    kind: "region",
    position: 1,
    leavesTerminal: false,
    defaultKeys: { mac: "F6", other: "F6" },
  },
  {
    id: "region_previous",
    title: "Previous region",
    kind: "region",
    position: -1,
    leavesTerminal: false,
    defaultKeys: { mac: "Shift+F6", other: "Shift+F6" },
  },
  ...AGENT_POSITIONS.map(agentAction),
  {
    id: "switcher",
    title: "Switch agent",
    kind: "switcher",
    position: null,
    leavesTerminal: true,
    defaultKeys: { mac: "Cmd+K", other: "Ctrl+Shift+K" },
  },
  {
    id: "jump",
    title: "Next that needs you",
    kind: "jump",
    position: null,
    leavesTerminal: true,
    defaultKeys: { mac: "Cmd+J", other: "Ctrl+Shift+J" },
  },
  {
    id: "office_hold",
    title: "Hold the office",
    kind: "office_hold",
    position: null,
    leavesTerminal: true,
    defaultKeys: { mac: "Cmd+Shift+H", other: "Ctrl+Shift+H" },
  },
];

/** The action with this id, or undefined. */
export function shortcutAction(id: string): ShortcutAction | undefined {
  return SHORTCUT_ACTIONS.find((action) => action.id === id);
}

export function defaultKeysOf(action: ShortcutAction, isMac: boolean): string {
  return isMac ? action.defaultKeys.mac : action.defaultKeys.other;
}
