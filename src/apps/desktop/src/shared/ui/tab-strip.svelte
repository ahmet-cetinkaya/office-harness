<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts" generics="Tab extends string">
  import { tabAfterKey } from "./tab-keys";

  interface Props {
    /** The accessible name of the group of tabs. */
    label: string;
    tab: Tab;
    tabs: readonly Tab[];
    labels: Record<Tab, string>;
    /** The element id of a tab, which its panel names. */
    tabId: (name: Tab) => string;
    panelId: string;
    /** The user asks for a tab; the owner may ask before it shows. */
    onshow: (tab: Tab) => void;
  }

  let { label, tab, tabs, labels, tabId, panelId, onshow }: Props = $props();

  let list = $state<HTMLElement | null>(null);

  function onkeydown(event: KeyboardEvent): void {
    const next = tabAfterKey(tab, event.key, tabs);
    if (next === null) return;
    event.preventDefault();
    onshow(next);
    list?.querySelector<HTMLElement>(`#${tabId(next)}`)?.focus();
  }
</script>

<!-- The 22 px tabs of the mockup keep a 24 px target through the pseudo
  element (WCAG 2.5.8). -->
<div
  bind:this={list}
  role="tablist"
  aria-label={label}
  class="flex max-w-full gap-0.5 rounded-[7px] border border-hair bg-s1 p-0.5"
>
  {#each tabs as name (name)}
    <button
      type="button"
      role="tab"
      id={tabId(name)}
      aria-selected={tab === name}
      aria-controls={panelId}
      tabindex={tab === name ? 0 : -1}
      class="relative h-[22px] rounded-[5px] px-2.5 text-[12.5px] text-mut after:absolute after:-inset-y-px after:inset-x-0 hover:text-fg aria-selected:bg-s2 aria-selected:text-fg"
      onclick={() => onshow(name)}
      {onkeydown}
    >
      {labels[name]}
    </button>
  {/each}
</div>
