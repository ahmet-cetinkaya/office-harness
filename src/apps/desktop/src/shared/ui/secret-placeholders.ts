// SPDX-License-Identifier: AGPL-3.0-or-later

/** `[secret NAME]`, which the office stores in place of a secret value. */
const PLACEHOLDER = /\[secret [A-Z][A-Z0-9_]*\]/g;

/**
 * What the placeholders in `text` mean for the agent, each named once, or null
 * for a text with none (0096/FR-003).
 */
export function secretPlaceholderText(text: string): string | null {
  const placeholders = [...new Set(text.match(PLACEHOLDER) ?? [])];
  const last = placeholders.pop();
  if (last === undefined) return null;
  if (placeholders.length === 0) {
    return `${last} stands for a stored secret. The agent does not get its value.`;
  }
  return `${placeholders.join(", ")} and ${last} stand for stored secrets. The agent does not get their values.`;
}
