// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ArtKind } from "../../../assets/characters/character-kind";
import { INK } from "../../../assets/characters/eye-shapes";

/**
 * The colors of each kind's art (`assets/characters/<kind>.svg`), which its
 * solid mascot keeps (0051/D19). Like the character art, they keep their
 * color in both themes.
 */
export const MASCOT_COLORS: Record<ArtKind, { body: string; feature: string }> =
  {
    claude: { body: "#b69ad8", feature: "#e6d8f5" },
    codex: { body: "#d8b24a", feature: "#5b4a22" },
    gemini: { body: "#cc5f55", feature: "#cc5f55" },
    opencode: { body: "#b4bcc8", feature: "#8c95a4" },
    general: { body: "#a8795a", feature: INK },
    placeholder: { body: "#9a9aa2", feature: INK },
  };

/** The brim of the cap of the codex art. */
export const CAP_BRIM_COLOR = "#3a2f14";
