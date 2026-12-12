// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CharacterKind } from "../../../assets/characters/character-kind";

/** The body color of each character kind: placeholder art until the design copy (0051/D13). */
export const KIND_COLORS: Record<CharacterKind, string> = {
  claude: "#8e7cc3",
  codex: "#5b8fa8",
  gemini: "#6aa08a",
  opencode: "#a08a5b",
  general: "#8a8f99",
};
