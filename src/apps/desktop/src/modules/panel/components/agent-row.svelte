<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { listStatusText, taskRowText, type Agent } from "../../agent";
  import { AGENT_ON_HOLD_TEXT } from "../../hold";
  import { hierarchyText, type AgentHierarchy } from "../models/panel";

  interface Props {
    agent: Agent;
    projectName: string | null;
    hierarchy: AgentHierarchy;
    /** True while the stop request of this agent is open. */
    isStopping: boolean;
    isSelected: boolean;
    /** True while the agent is on hold; the row says so as text. */
    isOnHold: boolean;
    onopen: (agentId: string) => void;
  }

  let {
    agent,
    projectName,
    hierarchy,
    isStopping,
    isSelected,
    isOnHold,
    onopen,
  }: Props = $props();

  const TASK_AGE_TICK_MS = 60_000;

  const hierarchyLine = $derived(hierarchyText(hierarchy));

  // The line is drawn from the clock, which ticks once a minute so the age
  // stays true, and only while the row has a task. A new task re-reads the
  // clock, since a row may be older than the task that just arrived.
  let now = $state(Date.now());
  $effect(() => {
    if (agent.task == null) return;
    void agent.task.set_at;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), TASK_AGE_TICK_MS);
    return () => clearInterval(timer);
  });
  const taskRow = $derived(
    agent.task == null ? null : taskRowText(agent.task, now),
  );

  // The name is set by hand so that it reads as one sentence in the row's
  // reading order (D11). The last line is visible text, so the name carries
  // it too; axe fails a label that leaves visible text out.
  const entryName = $derived(
    [
      agent.name,
      ...(projectName !== null ? [`project ${projectName}`] : []),
      listStatusText(agent, isStopping),
      ...(isOnHold ? [AGENT_ON_HOLD_TEXT] : []),
      ...(hierarchyLine === "" ? [] : [hierarchyLine]),
      ...(agent.last_line !== null ? [agent.last_line] : []),
      ...(taskRow !== null ? [taskRow] : []),
    ].join(", "),
  );

  const base =
    "flex min-h-11 w-full flex-col items-start rounded-md border px-3 py-2 text-left text-sm text-fg hover:bg-s2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc";
</script>

<li>
  <button
    type="button"
    aria-label={entryName}
    aria-current={isSelected ? "true" : undefined}
    class={base}
    onclick={() => onopen(agent.id)}
  >
    <span class="flex w-full flex-wrap items-center gap-x-2">
      <span class="font-medium">{agent.name}</span>
      {#if projectName !== null}
        <span class="text-mut">project {projectName}</span>
      {/if}
      <span class="text-mut">{listStatusText(agent, isStopping)}</span>
      {#if isOnHold}
        <span class="font-medium text-fg">{AGENT_ON_HOLD_TEXT}</span>
      {/if}
      {#if hierarchyLine !== ""}
        <span class="text-mut">{hierarchyLine}</span>
      {/if}
    </span>
    {#if agent.last_line !== null}
      <span class="line-clamp-1 text-mut">{agent.last_line}</span>
    {/if}
    {#if taskRow !== null}
      <span class="line-clamp-1 text-mut">{taskRow}</span>
    {/if}
  </button>
</li>
