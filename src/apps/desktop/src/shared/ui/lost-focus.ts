// SPDX-License-Identifier: AGPL-3.0-or-later

import { tick } from "svelte";

/**
 * Moves focus to `fallback` when the coming update of the page removes the
 * control in `region` that has it, so focus does not fall to the page. Call
 * it from an `$effect.pre` that reads what the update depends on.
 */
export async function keepFocusFrom(
  region: HTMLElement | null,
  fallback: () => HTMLElement | null | undefined,
): Promise<void> {
  const focused = document.activeElement;
  if (region === null || focused === null || !region.contains(focused)) return;
  await tick();
  const isLost =
    !focused.isConnected && document.activeElement === document.body;
  if (isLost) fallback()?.focus();
}
