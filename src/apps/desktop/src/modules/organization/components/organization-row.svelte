<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { listStatusText, type Agent } from "../../agent";
  import { GLYPH_SIZE, statusGlyphPath } from "$shared/ui/status-glyph";
  import { statusToneClass } from "$shared/ui/status-tone";
  import {
    isGroupKind,
    type OrganizationRow,
  } from "../models/organization-tree";
  import type { MenuAnchor } from "../models/row-actions";
  import {
    agentRowName,
    countsText,
    NO_LEAD_TEXT,
    ARCHIVED_STATUS_TEXT,
    ON_HOLD_MARK,
    PLACE_MARK,
    placeRowName,
    type AgentRowExtras,
  } from "../models/row-text";
  import PlaceIcon from "./place-icon.svelte";

  interface Props {
    row: OrganizationRow;
    /** Set on an agent row. */
    extras: AgentRowExtras | null;
    /** What is new or waits in the memory of a project or team, as text (0101). */
    memoryMark: string | null;
    isSelected: boolean;
    /** The row with tabindex 0 (roving tabindex). */
    isTabStop: boolean;
    isFocused: boolean;
    character: Snippet<[Agent]>;
    /** The inline rename field, shown in place of the name (FR-005). */
    renameField?: Snippet;
    onactivate: (row: OrganizationRow, element: HTMLElement) => void;
    ontoggle: (row: OrganizationRow) => void;
    onfocus: (row: OrganizationRow) => void;
    /** Opens the row action menu at this anchor (FR-007). */
    onmenu: (row: OrganizationRow, anchor: MenuAnchor) => void;
  }

  let {
    row,
    extras,
    memoryMark,
    isSelected,
    isTabStop,
    isFocused,
    character,
    renameField,
    onactivate,
    ontoggle,
    onfocus,
    onmenu,
  }: Props = $props();

  const isGroup = $derived(isGroupKind(row.kind));
  const isSelectable = $derived(!isGroup);
  const guideCount = $derived(row.level - 1);
  const placeMark = $derived(row.place === null ? null : PLACE_MARK[row.place]);
  const label = $derived(
    row.agent !== null && row.place !== null && extras !== null
      ? agentRowName({ agent: row.agent, place: row.place, ...extras })
      : placeRowName(row, memoryMark),
  );

  /**
   * A name starts at 8 letters and takes the free width up to its length. In
   * a narrow row a longer name goes down to 8 letters first, then the words
   * beside it are cut.
   */
  const NAME_WIDTH = "max-w-max shrink-0 grow basis-[8ch] truncate";
  /** Longer texts beside the name share the free width with it. */
  const SIDE_TEXT_WIDTH = "max-w-max grow basis-[8ch] truncate";

  let element = $state<HTMLElement>();

  // A drag that selects text in the row ends in a click; it must not
  // activate the row.
  function hasTextSelectedIn(rowElement: HTMLElement): boolean {
    const selection = window.getSelection();
    return (
      selection !== null &&
      !selection.isCollapsed &&
      rowElement.contains(selection.anchorNode)
    );
  }

  function activateFromClick(): void {
    if (element === undefined || hasTextSelectedIn(element)) return;
    onactivate(row, element);
  }

  function toggleFromSign(event: MouseEvent): void {
    event.stopPropagation();
    ontoggle(row);
  }

  function openMenuFromSign(event: MouseEvent): void {
    event.stopPropagation();
    if (event.currentTarget instanceof HTMLElement) {
      onmenu(row, event.currentTarget);
    }
  }

  /** A secondary click opens the menu at the pointer. */
  function openMenuAtPointer(event: MouseEvent): void {
    if (isGroup) return;
    event.preventDefault();
    const { clientX, clientY } = event;
    onmenu(row, {
      getBoundingClientRect: () => new DOMRect(clientX, clientY, 0, 0),
    });
  }
</script>

<!--
  One flat tree item: aria-level, aria-posinset, and aria-setsize carry the
  place in the tree (FR-008), so no role="group" nests the rows. The tree
  owns the keys. The expand sign and the menu sign are for the pointer only:
  aria-hidden, no tab stop, and no control inside the tree item (FR-007).
-->
<!-- The tree's keydown handler gives every row its keys. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  bind:this={element}
  role="treeitem"
  data-row-key={row.key}
  data-agent-id={row.kind === "agent" ? row.id : undefined}
  aria-label={label}
  aria-level={row.level}
  aria-posinset={row.position}
  aria-setsize={row.setSize}
  aria-expanded={row.hasRows ? row.isExpanded : undefined}
  aria-selected={isSelectable ? isSelected : undefined}
  tabindex={isTabStop ? 0 : -1}
  class={[
    "group flex min-h-7 w-full flex-col rounded-md pr-2 text-left text-ui text-fg hover:bg-s2",
    isSelected && "bg-s2 shadow-[inset_2px_0_0_var(--pri)]",
    isFocused && "outline-2 outline-offset-[-2px] outline-foc",
  ]}
  onclick={activateFromClick}
  onfocus={() => onfocus(row)}
  oncontextmenu={openMenuAtPointer}
>
  <div class="flex min-w-0 items-stretch gap-1.5">
    {#each { length: guideCount }, guide (guide)}
      <span aria-hidden="true" class="ml-2 w-2 shrink-0 border-l border-hair"
      ></span>
    {/each}
    <span class="flex min-w-0 flex-1 items-center gap-1.5 py-0.5">
      <span
        aria-hidden="true"
        class="w-3 shrink-0 cursor-default text-mut"
        onclick={row.hasRows ? toggleFromSign : undefined}
      >
        {row.hasRows ? (row.isExpanded ? "▾" : "▸") : ""}
      </span>
      {#if row.kind !== "agent"}
        <PlaceIcon kind={row.kind} />
      {/if}
      {#if row.agent !== null && extras !== null}
        <span class="block w-5 shrink-0">
          {@render character(row.agent)}
        </span>
        <svg
          class="block shrink-0 {statusToneClass(row.agent.status)}"
          width={GLYPH_SIZE}
          height={GLYPH_SIZE}
          viewBox="0 0 {GLYPH_SIZE} {GLYPH_SIZE}"
          fill="currentColor"
          fill-rule="evenodd"
          aria-hidden="true"
        >
          <path d={statusGlyphPath(row.agent.status)} />
        </svg>
        {#if renameField !== undefined}
          {@render renameField()}
        {:else}
          <span class="{NAME_WIDTH} font-mono font-medium">{row.name}</span>
        {/if}
        {#if placeMark !== null}
          <span class="shrink-0 text-mut">{placeMark}</span>
        {/if}
        {#if extras.otherProjectName !== null}
          <span class="{SIDE_TEXT_WIDTH} text-mut"
            >project: {extras.otherProjectName}</span
          >
        {/if}
        <span class="truncate"
          >{extras.archived === null
            ? listStatusText(row.agent, extras.isStopping)
            : ARCHIVED_STATUS_TEXT}</span
        >
        {#if extras.keepAwakeText != null}
          <span class="truncate text-mut">{extras.keepAwakeText}</span>
        {/if}
        {#if extras.archived?.placeText != null}
          <span class="{SIDE_TEXT_WIDTH} text-mut"
            >{extras.archived.placeText}</span
          >
        {/if}
        {#if extras.archived !== null}
          <span class="truncate text-mut">{extras.archived.dateText}</span>
        {/if}
        {#if extras.holdMark !== null}
          <span
            class={[
              "truncate",
              extras.holdMark === ON_HOLD_MARK ? "font-medium" : "text-mut",
            ]}>{extras.holdMark}</span
          >
        {/if}
        {#if row.needsYou}
          <span class="shrink-0 font-medium whitespace-nowrap text-bad"
            >needs you</span
          >
        {/if}
      {:else if renameField !== undefined}
        {@render renameField()}
      {:else}
        <span class={[NAME_WIDTH, isGroup ? "text-mut" : "font-medium"]}
          >{row.name}</span
        >
        {#if row.hasNoLead}
          <span class="truncate text-mut"
            >{NO_LEAD_TEXT}{row.counts === null ? "" : ","}</span
          >
        {/if}
        {#if row.counts !== null}
          <span class="truncate text-mut"
            >{isGroup
              ? countsText({ ...row.counts, running: 0, needsYou: 0 })
              : countsText(row.counts)}</span
          >
        {/if}
        {#if memoryMark !== null}
          <span
            data-memory-mark
            class="truncate rounded-[5px] border border-hair px-1"
            >{memoryMark}</span
          >
        {/if}
      {/if}
      {#if !isGroup}
        <span
          aria-hidden="true"
          onclick={openMenuFromSign}
          class={[
            "ml-auto shrink-0 text-mut opacity-0 group-hover:opacity-100",
            (isFocused || isSelected) && "opacity-100",
          ]}>⋯</span
        >
      {/if}
    </span>
  </div>
  {#if extras?.secondLine != null}
    <div class="flex min-w-0">
      {#each { length: guideCount }, guide (guide)}
        <span aria-hidden="true" class="ml-2 w-2 shrink-0"></span>
      {/each}
      <span class="truncate pb-0.5 pl-8 text-mut">{extras.secondLine}</span>
    </div>
  {/if}
</div>
