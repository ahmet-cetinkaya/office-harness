<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { parseMarkdown, type PageNode } from "../models/markdown";
  import { visibleBodyText } from "../models/visible-body-text";

  interface Props {
    /** The markdown text of a body or a comment, whoever wrote it. */
    body: string;
    /** Called with the address of a link that the person activated. */
    onOpenLink: (address: string) => void;
    /** The agents that a comment mentions, which the office keeps with it. */
    mentionIds?: string[];
    /** The name that an agent has now, or null when it is not in the office. */
    agentNameOf?: (agentId: string) => string | null;
  }

  let {
    body,
    onOpenLink,
    mentionIds = [],
    agentNameOf = () => null,
  }: Props = $props();

  const nodes = $derived(parseMarkdown(body, mentionIds));

  function mentionText(agentId: string, keptName: string): string {
    const name = agentNameOf(agentId);
    return name === null ? `@${keptName} (deleted)` : `@${name}`;
  }

  // Each text sits in its own element, so no direction character of one text
  // reorders another (0027/FR-003).
  const TEXT_CLASS = "[unicode-bidi:isolate] whitespace-pre-wrap";

  function openLink(event: MouseEvent, address: string) {
    event.preventDefault();
    onOpenLink(address);
  }
</script>

{#snippet nodeList(list: PageNode[])}
  {#each list as child, index (index)}
    {@render node(child)}
  {/each}
{/snippet}

{#snippet node(item: PageNode)}
  {#if item.type === "text"}
    <span class={TEXT_CLASS}>{visibleBodyText(item.value)}</span>
  {:else if item.type === "inlineCode"}
    <code class="{TEXT_CLASS} rounded-sm bg-s2 px-1 font-mono text-[0.9em]"
      >{visibleBodyText(item.value)}</code
    >
  {:else if item.type === "codeBlock"}
    {#if item.info !== null}
      <span class="font-mono text-xs text-mut {TEXT_CLASS}"
        >{visibleBodyText(item.info)}</span
      >
    {/if}
    <pre
      class="overflow-x-auto rounded-md border border-line bg-s2 p-2 font-mono text-sm"><code
        class={TEXT_CLASS}>{visibleBodyText(item.value)}</code
      ></pre>
  {:else if item.type === "break"}
    <br />
  {:else if item.type === "thematicBreak"}
    <hr class="border-line" />
  {:else if item.type === "heading"}
    <svelte:element this={`h${item.depth}`} class="font-semibold">
      {@render nodeList(item.children)}
    </svelte:element>
  {:else if item.type === "paragraph"}
    <p>{@render nodeList(item.children)}</p>
  {:else if item.type === "emphasis"}
    <em>{@render nodeList(item.children)}</em>
  {:else if item.type === "strong"}
    <strong>{@render nodeList(item.children)}</strong>
  {:else if item.type === "strikethrough"}
    <del>{@render nodeList(item.children)}</del>
  {:else if item.type === "quote"}
    <blockquote class="border-l-2 border-line pl-3 text-mut">
      {@render nodeList(item.children)}
    </blockquote>
  {:else if item.type === "mention"}
    <span
      data-part="mention"
      class="{TEXT_CLASS} rounded-sm bg-s2 px-1 font-medium text-fg"
      >{visibleBodyText(mentionText(item.agentId, item.name))}</span
    >
  {:else if item.type === "link"}
    <a
      href={item.address}
      title={visibleBodyText(item.address)}
      class="group relative text-acc underline"
      onclick={(event) => openLink(event, item.address)}
      onauxclick={(event) => event.preventDefault()}
    >
      {@render nodeList(item.children)}<span class="sr-only">
        (opens outside the app)</span
      >
      <!-- The title shows on hover only; focus shows the address here. -->
      <span
        aria-hidden="true"
        class="absolute top-full left-0 z-10 hidden max-w-[40ch] rounded-sm border border-line bg-s2 px-1 text-xs break-all text-fg no-underline group-focus-visible:block"
        >{visibleBodyText(item.address)}</span
      >
    </a>
  {:else if item.type === "list"}
    {#if item.ordered}
      <ol start={item.start} class="list-decimal pl-6">
        {@render nodeList(item.children)}
      </ol>
    {:else}
      <ul class="list-disc pl-6">{@render nodeList(item.children)}</ul>
    {/if}
  {:else if item.type === "listItem"}
    {#if item.marker === null}
      <li>{@render nodeList(item.children)}</li>
    {:else}
      <!-- The flex box is inside the item: an item that is a flex box itself
           is not counted in a numbered list. -->
      <li class="list-none">
        <div class="flex gap-2">
          <span class="shrink-0 font-mono">{item.marker}</span>
          <div class="min-w-0">{@render nodeList(item.children)}</div>
        </div>
      </li>
    {/if}
  {:else if item.type === "table"}
    <div class="overflow-x-auto">
      <table class="border-collapse">
        <tbody>
          {#each item.rows as row, rowIndex (rowIndex)}
            {@const CellTag = rowIndex === 0 ? "th" : "td"}
            <tr>
              {#each row as cell, cellIndex (cellIndex)}
                <svelte:element
                  this={CellTag}
                  class="border border-line px-2 py-1"
                  style:text-align={item.align[cellIndex] ?? undefined}
                >
                  {@render nodeList(cell)}
                </svelte:element>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
{/snippet}

<div class="flex flex-col gap-2 text-ui text-fg [overflow-wrap:anywhere]">
  {@render nodeList(nodes)}
</div>
