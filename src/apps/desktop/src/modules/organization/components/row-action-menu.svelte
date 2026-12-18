<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The action menu of one tree row (FR-007). It opens at the row for the keys
  and the menu sign, and at the pointer for a secondary click, so one menu
  serves the three ways in. The view hands focus back when it closes.
-->
<script lang="ts" generics="Id extends string">
  import { tick } from "svelte";
  import * as DropdownMenu from "$shared/ui/dropdown-menu";
  import type { MenuAnchor, RowActionGroup } from "../models/row-actions";

  /** One entry of the menu; the floor menu has no group and no danger. */
  interface MenuEntry<EntryId extends string> {
    id: EntryId;
    label: string;
    group?: RowActionGroup;
    isDanger?: boolean;
  }

  interface Props {
    /** The accessible name of the menu, such as "Actions for team Web". */
    label: string;
    actions: readonly MenuEntry<Id>[];
    anchor: MenuAnchor;
    onpick: (id: Id) => void;
    /** Called once the menu closed; `isPicked` is false for Escape or a
     * click outside. */
    onclose: (isPicked: boolean) => void;
  }

  let { label, actions, anchor, onpick, onclose }: Props = $props();

  let isOpen = $state(true);
  let isPicked = false;
  let content = $state<HTMLElement | null>(null);

  // The menu opens from a row, not from a trigger, so its first item takes
  // focus here, as a menu opened by a key does (WAI-ARIA menu pattern).
  function focusFirstItem(event: Event): void {
    event.preventDefault();
    content?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
  }

  // A list that changes under the open menu can remove the focused item, which
  // would leave focus on the page body.
  const listKey = $derived(actions.map((action) => action.id).join(","));
  $effect(() => {
    void listKey;
    void keepFocusInMenu();
  });

  async function keepFocusInMenu(): Promise<void> {
    await tick();
    if (content === null || content.contains(document.activeElement)) return;
    content.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
  }

  function pick(id: Id): void {
    isPicked = true;
    onpick(id);
  }
</script>

<DropdownMenu.Root
  bind:open={isOpen}
  onOpenChange={(open) => {
    if (!open) onclose(isPicked);
  }}
>
  <DropdownMenu.Content
    bind:ref={content}
    aria-label={label}
    customAnchor={anchor}
    align="start"
    onOpenAutoFocus={focusFirstItem}
    onCloseAutoFocus={(event) => event.preventDefault()}
  >
    {#each actions as action, index (action.id)}
      {#if index > 0 && actions[index - 1].group !== action.group}
        <DropdownMenu.Separator />
      {/if}
      <DropdownMenu.Item
        isDanger={action.isDanger}
        onSelect={() => pick(action.id)}
      >
        {action.label}
      </DropdownMenu.Item>
    {/each}
  </DropdownMenu.Content>
</DropdownMenu.Root>
