<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import TreeRow from "./tree-row.svelte";
  import { GLYPH_SIZE, statusGlyphPath } from "$shared/ui/status-glyph";
  import { statusToneClass } from "$shared/ui/status-tone";
  import type { Agent } from "../../agent";
  import type { HierarchyNode } from "../models/hierarchy";

  interface Props {
    node: HierarchyNode;
    /** The agents of the office, for the character and glyph of agent rows. */
    agentById: ReadonlyMap<string, Agent>;
    /** The drawing of an agent's character, which the shell owns. */
    character: Snippet<[Agent]>;
    selectedAgentId: string | null;
    /** The row that holds focus, or null before the first focus. */
    activeId: string | null;
    /** The id that takes focus when nothing else does (roving tabindex). */
    firstId: string | null;
    onactivate: (node: HierarchyNode) => void;
    /** Keeps the active row in step when focus arrives from outside. */
    onfocus: (node: HierarchyNode) => void;
    /** The tree's key model, run on the row that has the event. */
    onkeydown: (event: KeyboardEvent) => void;
  }

  let {
    node,
    agentById,
    character,
    selectedAgentId,
    activeId,
    firstId,
    onactivate,
    onfocus,
    onkeydown,
  }: Props = $props();

  const base =
    "flex min-h-7 w-full items-stretch gap-1.5 rounded-md pr-2 text-left text-ui text-fg hover:bg-s2";
  const isBranch = $derived(node.children.length > 0);
  const agent = $derived(
    node.agentId === null ? undefined : agentById.get(node.agentId),
  );
  // One guide per level above the row, so the depth is drawn at the same
  // width on every level and the rows never narrow.
  const guideCount = $derived(node.level - 1);
</script>

<!--
  One row of the hierarchy tree, recursive so that each expanded parent holds
  its children in a role="group". The accessible name carries title, role, and
  status as text; aria-level and aria-expanded carry depth and state, never
  color or indentation alone; the guides, character, and glyph are drawn
  only. Click and Enter activate the row; no control
  sits inside the treeitem. The tree container owns the key handling, which
  the key events reach by bubbling.
-->
<div
  role="treeitem"
  data-node-id={node.id}
  aria-label={node.name}
  aria-level={node.level}
  aria-expanded={isBranch ? node.expanded : undefined}
  aria-selected={node.agentId !== null
    ? node.agentId === selectedAgentId
    : undefined}
  tabindex={node.id === (activeId ?? firstId) ? 0 : -1}
  class={base}
  onclick={() => onactivate(node)}
  onfocus={() => onfocus(node)}
  {onkeydown}
>
  {#each { length: guideCount }, guide (guide)}
    <span aria-hidden="true" class="ml-2 w-2 shrink-0 border-l border-hair"
    ></span>
  {/each}
  <span class="flex min-w-0 items-center gap-1.5 py-0.5">
    <span aria-hidden="true" class="w-3 shrink-0 text-mut">
      {isBranch ? (node.expanded ? "▾" : "▸") : ""}
    </span>
    {#if agent !== undefined}
      <span class="block w-5 shrink-0">
        {@render character(agent)}
      </span>
      <!-- A block box of the glyph's own size: an inline svg sat on the text
        baseline, which put the play triangle off the caret's line. -->
      <svg
        class="block shrink-0 {statusToneClass(agent.status)}"
        width={GLYPH_SIZE}
        height={GLYPH_SIZE}
        viewBox="0 0 {GLYPH_SIZE} {GLYPH_SIZE}"
        fill="currentColor"
        fill-rule="evenodd"
        aria-hidden="true"
      >
        <path d={statusGlyphPath(agent.status)} />
      </svg>
    {/if}
    <span class={["truncate font-medium", node.agentId !== null && "font-mono"]}
      >{node.title}</span
    >
    {#if node.meta !== ""}
      <span class="truncate text-mut">{node.meta}</span>
    {/if}
  </span>
</div>
{#if isBranch && node.expanded}
  <div role="group" class="flex flex-col">
    {#each node.children as child (child.id)}
      <TreeRow
        node={child}
        {agentById}
        {character}
        {selectedAgentId}
        {activeId}
        {firstId}
        {onactivate}
        {onfocus}
        {onkeydown}
      />
    {/each}
  </div>
{/if}
