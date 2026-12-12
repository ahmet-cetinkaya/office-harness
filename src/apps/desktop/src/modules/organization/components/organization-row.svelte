<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { listStatusText, type Agent } from "../../agent";
  import { GLYPH_SIZE, statusGlyphPath } from "$shared/ui/status-glyph";
  import { statusToneClass } from "$shared/ui/status-tone";
  import type { OrganizationRow } from "../models/organization-tree";
  import {
    agentRowName,
    countsText,
    ON_HOLD_MARK,
    PLACE_MARK,
    placeRowName,
    type AgentRowExtras,
  } from "../models/row-text";

  interface Props {
    row: OrganizationRow;
    /** Set on an agent row. */
    extras: AgentRowExtras | null;
    isSelected: boolean;
    /** The row with tabindex 0 (roving tabindex). */
    isTabStop: boolean;
    isFocused: boolean;
    character: Snippet<[Agent]>;
    onactivate: (row: OrganizationRow, element: HTMLElement) => void;
    ontoggle: (row: OrganizationRow) => void;
    onfocus: (row: OrganizationRow) => void;
  }

  let {
    row,
    extras,
    isSelected,
    isTabStop,
    isFocused,
    character,
    onactivate,
    ontoggle,
    onfocus,
  }: Props = $props();

  const isGroup = $derived(row.kind === "no_project" || row.kind === "no_team");
  const isSelectable = $derived(!isGroup);
  const guideCount = $derived(row.level - 1);
  const placeMark = $derived(row.place === null ? null : PLACE_MARK[row.place]);
  const label = $derived(
    row.agent !== null && row.place !== null && extras !== null
      ? agentRowName({ agent: row.agent, place: row.place, ...extras })
      : placeRowName(row),
  );

  let element = $state<HTMLElement>();

  function toggleFromSign(event: MouseEvent): void {
    event.stopPropagation();
    ontoggle(row);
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
    isSelected && "bg-s2 shadow-[inset_2px_0_0_var(--acc)]",
    isFocused && "outline-2 outline-offset-[-2px] outline-foc",
  ]}
  onclick={() => element !== undefined && onactivate(row, element)}
  onfocus={() => onfocus(row)}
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
        <span class="truncate font-mono font-medium">{row.name}</span>
        {#if placeMark !== null}
          <span class="shrink-0 text-mut">{placeMark}</span>
        {/if}
        {#if extras.otherProjectName !== null}
          <span class="truncate text-mut"
            >project: {extras.otherProjectName}</span
          >
        {/if}
        <span class="shrink-0 whitespace-nowrap"
          >{listStatusText(row.agent, extras.isStopping)}</span
        >
        {#if extras.holdMark !== null}
          <span
            class={[
              "shrink-0 whitespace-nowrap",
              extras.holdMark === ON_HOLD_MARK ? "font-medium" : "text-mut",
            ]}>{extras.holdMark}</span
          >
        {/if}
        {#if row.needsYou}
          <span class="shrink-0 font-medium whitespace-nowrap text-bad"
            >needs you</span
          >
        {/if}
      {:else}
        <span class={["truncate", isGroup ? "text-mut" : "font-medium"]}
          >{row.name}</span
        >
        {#if row.counts !== null}
          <span class="shrink-0 whitespace-nowrap text-mut"
            >{isGroup
              ? countsText({ ...row.counts, running: 0, needsYou: 0 })
              : countsText(row.counts)}</span
          >
        {/if}
      {/if}
      {#if !isGroup}
        <span
          aria-hidden="true"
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
