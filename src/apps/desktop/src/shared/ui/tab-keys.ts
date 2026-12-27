// SPDX-License-Identifier: AGPL-3.0-or-later

/** The tab that an arrow, Home, or End key moves to, or null for other keys. */
export function tabAfterKey<Tab extends string>(
  tab: Tab,
  key: string,
  tabs: readonly Tab[],
): Tab | null {
  const index = tabs.indexOf(tab);
  const last = tabs.length - 1;
  const targets: Record<string, number> = {
    ArrowRight: index === last ? 0 : index + 1,
    ArrowLeft: index === 0 ? last : index - 1,
    Home: 0,
    End: last,
  };
  const target = targets[key];
  return target === undefined ? null : tabs[target];
}
