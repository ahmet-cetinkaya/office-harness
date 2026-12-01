<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { shownStatusText, type Agent } from "../../agent";
  import { spaceSelect } from "$shared/ui/space-select";

  interface Props {
    agent: Agent;
    /** The agent's project's name, or null on the no-project floor. */
    projectName: string | null;
    /** True while the agent's stop request is open. */
    isStopping: boolean;
    /** Moves focus within the floor on an arrow key (D9). */
    onnavigate?: (event: KeyboardEvent) => void;
    /** Click or Enter: opens the agent in the agent region. */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Space: selects the agent and leaves focus on the desk. */
    onselect: (agentId: string) => void;
    isSelected: boolean;
  }

  let {
    agent,
    projectName,
    isStopping,
    onnavigate,
    onopen,
    onselect,
    isSelected,
  }: Props = $props();

  const space = spaceSelect(() => onselect(agent.id));

  // The name is set by hand so that it reads as one sentence (D4). It
  // carries everything the desk shows, as in the panel row, so axe accepts
  // the label.
  const entryName = $derived(
    [
      agent.name,
      ...(projectName !== null ? [`project ${projectName}`] : []),
      shownStatusText(agent, isStopping),
      ...(agent.last_line !== null ? [agent.last_line] : []),
    ].join(", "),
  );
</script>

<button
  type="button"
  data-agent-id={agent.id}
  aria-label={entryName}
  aria-current={isSelected ? "true" : undefined}
  class="flex w-full flex-col items-start gap-1 rounded-md border border-line bg-card px-3 py-2 text-left text-sm text-fg hover:bg-s2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc aria-[current=true]:ring-2 aria-[current=true]:ring-pri"
  onkeydown={(event) => {
    space.onkeydown(event);
    onnavigate?.(event);
  }}
  onkeyup={space.onkeyup}
  onclick={(event) => onopen(agent.id, event.currentTarget)}
>
  <span class="w-full truncate font-medium">{agent.name}</span>
  {#if projectName !== null}
    <span class="text-mut">project {projectName}</span>
  {/if}
  <span class="text-mut">{shownStatusText(agent, isStopping)}</span>
  {#if agent.last_line !== null}
    <span class="w-full truncate text-mut">{agent.last_line}</span>
  {/if}
</button>
