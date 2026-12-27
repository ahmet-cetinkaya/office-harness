<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { ContentField, EntryContent } from "../models/memory-entry";

  interface Props {
    content: EntryContent;
    /** The fields that another content beside this one has otherwise. */
    changed?: ReadonlySet<ContentField>;
  }

  let { content, changed = new Set() }: Props = $props();
</script>

{#snippet changedWord(field: ContentField)}
  {#if changed.has(field)}
    <span class="rounded-[5px] border border-hair px-1 text-xs">changed</span>
  {/if}
{/snippet}

<!-- Plain text only: an entry can hold any text of an agent (0015/FR-003). -->
<dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1">
  <dt class="text-mut">Title</dt>
  <dd class="[overflow-wrap:anywhere]">
    {content.title}
    {@render changedWord("title")}
  </dd>
  <dt class="text-mut">Text</dt>
  <dd class="[overflow-wrap:anywhere] whitespace-pre-wrap">
    {content.text}
    {@render changedWord("text")}
  </dd>
  <dt class="text-mut">Kind</dt>
  <dd>
    {content.kind}
    {@render changedWord("kind")}
  </dd>
  <dt class="text-mut">Source</dt>
  <dd class="[overflow-wrap:anywhere] font-mono">
    {content.source ?? "none"}
    {@render changedWord("source")}
  </dd>
</dl>
