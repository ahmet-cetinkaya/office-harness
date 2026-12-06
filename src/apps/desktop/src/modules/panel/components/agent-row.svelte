<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { listStatusText, taskRowText, type Agent } from "../../agent";
  import { AGENT_ON_HOLD_TEXT } from "../../hold";
  import { spaceSelect } from "$shared/ui/space-select";
  import { MEDIUM_COLUMN, WIDE_COLUMN } from "./agent-columns";
  import { roleText } from "../../hierarchy";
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
    /** Click or Enter: opens the agent in the agent region. */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Space: selects the agent and leaves focus on the row. */
    onselect: (agentId: string) => void;
  }

  let {
    agent,
    projectName,
    hierarchy,
    isStopping,
    isSelected,
    isOnHold,
    onopen,
    onselect,
  }: Props = $props();

  interface StatusMark {
    glyph: string;
    /** The text colour class: a token, and never the only sign (the word follows). */
    tone: string;
  }

  const STATUS_MARKS: Record<string, StatusMark> = {
    starting: { glyph: "◌", tone: "text-mut" },
    working: { glyph: "●", tone: "text-ok" },
    waiting_for_input: { glyph: "◆", tone: "text-acc" },
    failed: { glyph: "✕", tone: "text-bad" },
    interrupted: { glyph: "▲", tone: "text-bad" },
  };
  const IDLE_MARK: StatusMark = { glyph: "○", tone: "text-mut" };

  const space = spaceSelect(() => onselect(agent.id));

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

  const mark = $derived(STATUS_MARKS[agent.status] ?? IDLE_MARK);

  const cell = "px-3 py-1.5 align-middle";
  const mediumCell = `${cell} ${MEDIUM_COLUMN}`;
  const wideCell = `${cell} ${WIDE_COLUMN} whitespace-nowrap`;
</script>

<tr
  class="relative border-b border-rowline last:border-b-0 hover:bg-s2 has-[[aria-current=true]]:bg-s2"
>
  <td class={cell}>
    <!-- The button covers the whole row, so a click anywhere opens the agent. -->
    <button
      type="button"
      data-agent-id={agent.id}
      aria-label={entryName}
      aria-current={isSelected ? "true" : undefined}
      class="font-mono font-medium text-fg after:absolute after:inset-0"
      onclick={(event) => onopen(agent.id, event.currentTarget)}
      {...space}
    >
      {agent.name}
    </button>
  </td>
  <td class={cell}>
    <span class="whitespace-nowrap">
      <span aria-hidden="true" class={mark.tone}>{mark.glyph}</span>
      {listStatusText(agent, isStopping)}
      {#if isOnHold}
        <span class="font-medium">{AGENT_ON_HOLD_TEXT}</span>
      {/if}
    </span>
  </td>
  <td class="{wideCell} text-mut">
    {hierarchy.role === null ? "" : roleText(hierarchy.role)}
  </td>
  <td class="{wideCell} text-mut">{hierarchy.teamName ?? ""}</td>
  <td class="{mediumCell} text-mut">{projectName ?? ""}</td>
  <td class="{mediumCell} w-full max-w-0 truncate text-mut">
    {agent.last_line ?? ""}
    {#if taskRow !== null}
      <span class="block truncate">{taskRow}</span>
    {/if}
  </td>
</tr>
