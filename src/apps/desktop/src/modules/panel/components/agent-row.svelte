<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { listStatusText, taskRowText, type Agent } from "../../agent";
  import { AGENT_ON_HOLD_TEXT } from "../../hold";
  import { spaceSelect } from "$shared/ui/space-select";
  import { GLYPH_SIZE, statusGlyphPath } from "$shared/ui/status-glyph";
  import { WIDE_COLUMN } from "./agent-columns";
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

  const STATUS_TONES: Record<string, string> = {
    working: "text-ok",
    waiting_for_input: "text-acc",
    failed: "text-bad",
    interrupted: "text-bad",
  };
  const MUTED_TONE = "text-mut";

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

  const tone = $derived(STATUS_TONES[agent.status] ?? MUTED_TONE);

  // Elements in the row that act on their own; a click on one of them is not
  // a click on the row.
  const OWN_CONTROLS = "button, a, input, select, textarea, label";
  let nameButton = $state<HTMLButtonElement>();

  // A drag that selects text ends in a click; it must not open the agent.
  function hasTextSelectedIn(row: HTMLElement): boolean {
    const selection = window.getSelection();
    return (
      selection !== null &&
      !selection.isCollapsed &&
      row.contains(selection.anchorNode)
    );
  }

  // The whole row opens the agent. The click is handled here, not by an
  // overlay on the name button, because WebKit did not apply position:relative
  // to table rows until 2026, so an overlay spanned the whole table there.
  function openFromRow(
    event: MouseEvent & { currentTarget: HTMLElement },
  ): void {
    const target = event.target;
    const isOnOwnControl =
      target instanceof Element && target.closest(OWN_CONTROLS) !== null;
    if (isOnOwnControl || nameButton === undefined) return;
    if (hasTextSelectedIn(event.currentTarget)) return;
    onopen(agent.id, nameButton);
  }

  // Below the md width the project and the last lines stack under the name
  // (the row is a flex box then) instead of leaving the list.
  const cell = "px-3 py-1.5 align-middle max-md:py-0.5";
  const stackedCell = `${cell} max-md:block max-md:w-full max-md:truncate`;
  const wideCell = `${cell} ${WIDE_COLUMN} whitespace-nowrap`;
</script>

<!-- The name button below is the keyboard way in; this click is the pointer's. -->
<tr
  class="cursor-pointer border-b border-rowline last:border-b-0 hover:bg-s2 has-[[aria-current=true]]:bg-s2 max-md:flex max-md:flex-wrap max-md:items-center max-md:py-1"
  onclick={openFromRow}
>
  <td class={cell}>
    <button
      bind:this={nameButton}
      type="button"
      data-agent-id={agent.id}
      aria-label={entryName}
      aria-current={isSelected ? "true" : undefined}
      class="font-mono font-medium text-fg"
      onclick={(event) => onopen(agent.id, event.currentTarget)}
      {...space}
    >
      {agent.name}
    </button>
  </td>
  <td class={cell}>
    <span class="whitespace-nowrap">
      <svg
        class="inline-block align-text-bottom {tone}"
        width={GLYPH_SIZE}
        height={GLYPH_SIZE}
        viewBox="0 0 {GLYPH_SIZE} {GLYPH_SIZE}"
        fill="currentColor"
        fill-rule="evenodd"
        aria-hidden="true"
      >
        <path d={statusGlyphPath(agent.status)} />
      </svg>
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
  <td class="{stackedCell} text-mut">{projectName ?? ""}</td>
  <td class="{stackedCell} w-full md:max-w-0 truncate text-mut">
    {agent.last_line ?? ""}
    {#if taskRow !== null}
      <span class="block truncate">{taskRow}</span>
    {/if}
  </td>
</tr>
