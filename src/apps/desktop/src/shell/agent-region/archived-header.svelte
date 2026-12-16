<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The header of an archived agent (0044 design, "Agent region of an archived
  agent"): the name, "archived" as text, the last place, and what the archive
  kept. It has no Start, Wake, Stop, Hold, or New task.
-->
<script lang="ts">
  import { GLYPH_SIZE, statusGlyphPath } from "$shared/ui/status-glyph";
  import type { ArchivedAgent } from "../../modules/agent";
  import { ARCHIVED_STATUS_TEXT } from "../../modules/organization";
  import Character from "../assets/characters/character.svelte";
  import { archivedNoteText } from "./archived-agent-text";

  interface Props {
    agent: ArchivedAgent;
    /** The last place and own project as text, or null for a CEO. */
    placeText: string | null;
  }

  let { agent, placeText }: Props = $props();
</script>

<header class="flex flex-col border-b border-hair">
  <div class="flex min-h-10 items-center gap-2 px-3">
    <span class="block w-[18px] shrink-0">
      <Character command={agent.command} status={agent.status} />
    </span>
    <h2
      id="agent-heading"
      tabindex="-1"
      class="min-w-0 truncate font-mono text-xs font-bold text-fg"
      title={agent.name}
    >
      {agent.name}
    </h2>
    <p
      class="flex shrink-0 items-center gap-1.5 rounded-full bg-s2 px-2 py-px text-xs text-fg"
    >
      <svg
        width={GLYPH_SIZE}
        height={GLYPH_SIZE}
        viewBox="0 0 {GLYPH_SIZE} {GLYPH_SIZE}"
        fill="currentColor"
        fill-rule="evenodd"
        aria-hidden="true"
      >
        <path d={statusGlyphPath(agent.status)} />
      </svg>
      <span>{ARCHIVED_STATUS_TEXT}</span>
    </p>
    {#if placeText !== null}
      <p class="min-w-0 truncate text-xs text-mut" title={placeText}>
        {placeText}
      </p>
    {/if}
  </div>
  <p class="px-3 pb-2 text-ui text-mut">
    {archivedNoteText(agent.archive.at, agent.archive.by)}
  </p>
</header>
