<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { ActionRecord } from "../../audit";
  import { AGENT_ON_HOLD_TEXT } from "../../hold";
  import {
    ASLEEP_STATUS,
    INITIAL_SLEEP,
    isWakeBusy,
    wakeText,
    type SleepController,
  } from "../../sleep";
  import {
    agentKeepAwakeText,
    isActive,
    sessionNoteText,
    statusSourceText,
    type Agent,
  } from "../models/agent";
  import { taskLabel } from "../models/task-text";
  import {
    confirmationText,
    needsConfirmation,
    type Confirmation,
  } from "../services/confirmations";
  import { createCountdownClock } from "../state/countdown-clock.svelte";
  import type { AgentDetails, FailureText } from "../state/office-controller";
  import TaskEditor from "./task-editor.svelte";
  import ConfirmDialog from "./confirm-dialog.svelte";
  import SessionList from "./session-list.svelte";

  interface Props {
    /** Wakes the agent when it is asleep (0018). */
    sleep: SleepController;
    agent: Agent;
    details: AgentDetails;
    /** The text that came with the status, for example why the agent failed. */
    statusDetail: string | null;
    projectName: string | null;
    /** Who created the temp, as text; null for an agent that is not a temp. */
    creatorName?: string | null;
    isBusy: boolean;
    /** True while the agent is on hold (0007). */
    isOnHold: boolean;
    /** Why the office held the agent by itself, or null for a hold by the user. */
    holdNote: string | null;
    onstart: () => void;
    onnewtask: () => void;
    oncontinue: (sessionId: string) => void;
    onrenamesession: (name: string | null) => Promise<FailureText>;
    /** True when the caller asks its own delete question (the agent has
     * descendants), so Delete calls `ondelete` without this confirmation. */
    asksDeleteElsewhere?: boolean;
    /** Deletes a temp from here; an agent that is not a temp is archived (0044). */
    ondelete: () => void;
    /** Opens the archive question of an agent that is not a temp (0044/FR-001). */
    onarchive: () => void;
    onsavetask: (text: string) => Promise<FailureText>;
    /** Opens the "save as template" dialog for this agent (0009). */
    onsaveastemplate: () => void;
    onretry: () => void;
  }

  let {
    sleep,
    agent,
    details,
    statusDetail,
    projectName,
    creatorName = null,
    isBusy,
    isOnHold,
    holdNote,
    onstart,
    onnewtask,
    oncontinue,
    onrenamesession,
    asksDeleteElsewhere = false,
    ondelete,
    onarchive,
    onsavetask,
    onsaveastemplate,
    onretry,
  }: Props = $props();

  // Stopping and holding are the agent region's header actions, and the
  // system prompt is in the Settings tab.
  type DetailsConfirmation = Extract<
    Confirmation,
    { kind: "delete" | "new_task" | "continue" }
  >;

  let confirmation = $state<DetailsConfirmation | null>(null);
  const isRunning = $derived(isActive(agent.status));
  const sourceText = $derived(statusSourceText(agent));
  const noteText = $derived(sessionNoteText(agent));
  const countdown = createCountdownClock(
    () => agent.keep_awake_state?.state === "retry_wait",
  );
  const keepAwakeText = $derived(agentKeepAwakeText(agent, countdown.now));
  const isAsleep = $derived(agent.status === ASLEEP_STATUS);
  let sleepSnapshot = $state(INITIAL_SLEEP);
  $effect(() => sleep.subscribe((next) => (sleepSnapshot = next)));
  const wakeEntry = $derived(sleepSnapshot.wakes[agent.id]);

  function ask(next: DetailsConfirmation): void {
    // The delete of an agent with a worktree or with descendants asks its
    // own question, which is also the confirmation (0010/FR-005,
    // 0002/FR-006).
    const asksElsewhere =
      next.kind === "delete" && (agent.worktree != null || asksDeleteElsewhere);
    if (needsConfirmation(next) && !asksElsewhere) confirmation = next;
    else run(next);
  }

  function confirm(): void {
    if (confirmation === null) return;
    const confirmed = confirmation;
    confirmation = null;
    run(confirmed);
  }

  function run(chosen: DetailsConfirmation): void {
    if (chosen.kind === "delete") ondelete();
    else if (chosen.kind === "new_task") onnewtask();
    else oncontinue(chosen.sessionId);
  }
</script>

<section aria-labelledby="details-heading" class="flex flex-col gap-4">
  <header class="flex flex-col gap-2">
    <h3 id="details-heading" class="text-[13px] font-semibold text-fg">
      Details
    </h3>
    <dl
      class="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-ui text-fg"
    >
      {#if sourceText !== null}
        <dt class="font-semibold">Status source</dt>
        <dd>{sourceText}</dd>
      {/if}
      {#if noteText !== null}
        <dt class="font-semibold">Session note</dt>
        <dd>{noteText}</dd>
      {/if}
      {#if isOnHold}
        <dt class="font-semibold">Hold</dt>
        <dd>{AGENT_ON_HOLD_TEXT}{holdNote === null ? "" : `. ${holdNote}`}</dd>
      {/if}
      {#if keepAwakeText !== null}
        <dt class="font-semibold">Keep awake</dt>
        <dd>{keepAwakeText}</dd>
      {/if}
      {#if projectName !== null}
        <dt class="font-semibold">Project</dt>
        <dd>{projectName}</dd>
      {/if}
      {#if agent.temp}
        <dt class="font-semibold">Temp</dt>
        <dd class="break-words">
          {agent.temp.objective}
          <span class="block text-mut">
            Created by {creatorName}
          </span>
        </dd>
      {/if}
      {#if agent.worktree}
        <dt class="font-semibold">Branch</dt>
        <dd class="break-all">{agent.worktree.branch}</dd>
        <dt class="font-semibold">Base</dt>
        <dd class="break-all">{agent.worktree.base}</dd>
        <dt class="font-semibold">Worktree folder</dt>
        <dd class="break-all">{agent.worktree.folder}</dd>
      {/if}
    </dl>
    <TaskEditor
      task={agent.task ?? null}
      label={taskLabel(agent)}
      {isBusy}
      onsave={onsavetask}
    />
    {#if statusDetail !== null}
      <p class="rounded-md border border-hair bg-s1 p-3 text-ui text-fg">
        <strong>Last message:</strong>
        {statusDetail}
      </p>
    {/if}
    <div class="flex flex-wrap gap-3">
      {#if isAsleep}
        <Button
          size="compact"
          disabled={isWakeBusy(wakeEntry)}
          onclick={() => void sleep.wake(agent.id)}
        >
          Wake
        </Button>
      {:else if !isRunning}
        <Button size="compact" disabled={isBusy} onclick={onstart}
          >Start agent</Button
        >
      {/if}
      <Button
        size="compact"
        variant="secondary"
        disabled={isBusy}
        onclick={() => ask({ kind: "new_task", isRunning })}
      >
        Start new task
      </Button>
      <Button size="compact" variant="secondary" onclick={onsaveastemplate}>
        Save as template
      </Button>
    </div>
    <!-- Always in the page, so that a screen reader hears the first result
         of a wake started here (0018/FR-008). -->
    <p role="status" aria-label="Wake result" class="text-ui text-fg">
      {wakeEntry === undefined ? "" : wakeText(wakeEntry)}
    </p>
    <!-- Apart from the harmless actions, so a slip does not land on it. -->
    <div class="flex flex-wrap gap-3 border-t border-hair pt-3">
      {#if agent.temp}
        <Button
          size="compact"
          variant="outline-danger"
          disabled={isBusy}
          onclick={() => ask({ kind: "delete" })}
        >
          Delete agent
        </Button>
      {:else}
        <Button
          size="compact"
          variant="secondary"
          disabled={isBusy}
          onclick={onarchive}
        >
          Archive
        </Button>
      {/if}
    </div>
  </header>

  {#if details.phase === "loading"}
    <p role="status" class="text-ui text-mut">Loading the agent's details.</p>
  {:else if details.phase === "failed"}
    <FailureMessage
      lead="The details did not load."
      message={details.failure ?? ""}
    />
    <div>
      <Button size="compact" variant="secondary" onclick={onretry}
        >Try again</Button
      >
    </div>
  {:else}
    <SessionList
      sessions={details.sessions}
      {isBusy}
      oncontinue={(sessionId) =>
        ask({ kind: "continue", sessionId, isRunning })}
      onrename={onrenamesession}
    />
    <ActionRecord entries={details.actions} />
  {/if}
</section>

{#if confirmation !== null}
  <ConfirmDialog
    text={confirmationText(confirmation, agent.name)}
    onconfirm={confirm}
    oncancel={() => (confirmation = null)}
  />
{/if}
