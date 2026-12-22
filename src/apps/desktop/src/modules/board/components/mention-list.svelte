<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { MentionAgent } from "../models/mention";

  interface Props {
    id: string;
    agents: MentionAgent[];
    activeIndex: number;
    /** The id of the option at a place, which the editor names as active. */
    optionId: (index: number) => string;
    onchoose: (agent: MentionAgent) => void;
  }

  let { id, agents, activeIndex, optionId, onchoose }: Props = $props();

  let list = $state<HTMLElement | null>(null);

  // The list opens under the editor, which can be at the end of the page.
  $effect(() => {
    list?.children[activeIndex]?.scrollIntoView({ block: "nearest" });
  });
</script>

<ul
  bind:this={list}
  {id}
  role="listbox"
  aria-label="Agents"
  class="flex flex-col rounded-md border border-line bg-card p-1 text-ui"
>
  {#each agents as agent, index (agent.id)}
    <!-- The keys of the list are in the editor, which keeps the focus. -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <li
      id={optionId(index)}
      role="option"
      aria-selected={index === activeIndex}
      dir="auto"
      class="min-h-6 cursor-pointer rounded-sm px-2 py-1 [overflow-wrap:anywhere] text-fg hover:bg-s2 aria-selected:bg-s2 aria-selected:outline-2 aria-selected:-outline-offset-2 aria-selected:outline-foc"
      onpointerdown={(event) => event.preventDefault()}
      onclick={() => onchoose(agent)}
    >
      {agent.name}
    </li>
  {/each}
</ul>
