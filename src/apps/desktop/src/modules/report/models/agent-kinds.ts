// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  CHARACTER_KINDS,
  characterKindOf,
  type CharacterKind,
} from "../../../shell/assets/characters/character-kind";

/** How the issue writes the general kind. */
const GENERAL_KIND_NAME = "other";

function kindName(kind: CharacterKind): string {
  return kind === "general" ? GENERAL_KIND_NAME : kind;
}

/**
 * The kinds of the agents that run `commands`, once each, in the fixed order
 * of the character kinds with "other" for the general kind last (0072/FR-005).
 * Only the kind leaves here, never the command or its folders.
 */
export function agentKindsOf(commands: string[]): string[] {
  const present = new Set(commands.map(characterKindOf));
  return CHARACTER_KINDS.filter((kind) => present.has(kind)).map(kindName);
}
