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
    type SleepController,
  } from "../../sleep";
  import {
    isActive,
    shownStatusText,
    statusSourceText,
    type Agent,
  } from "../models/agent";
  import {
    confirmationText,
    needsConfirmation,
    type Confirmation,
  } from "../services/confirmations";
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
    /** True while the stop request of this agent is open. */
    isStopping: boolean;
    /** True while the agent is on hold (0007). */
    isOnHold: boolean;
    /** Why the office held the agent by itself, or null for a hold by the user. */
    holdNote: string | null;
    onstart: () => void;
    onnewtask: () => void;
    oncontinue: (sessionId: string) => void;
    ondelete: () => void;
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
    isStopping,
    isOnHold,
    holdNote,
    onstart,
    onnewtask,
    oncontinue,
    ondelete,
    onsavetask,
    onsaveastemplate,
    onretry,
  }: Props = $props();

  // Stopping and holding are the agent region's header actions.
  type DetailsConfirmation = Exclude<
    Confirmation,
    { kind: "stop" } | { kind: "end_temp" }
  >;

  let confirmation = $state<DetailsConfirmation | null>(null);
  const isRunning = $derived(isActive(agent.status));
  const sourceText = $derived(statusSourceText(agent));
  const isAsleep = $derived(agent.status === ASLEEP_STATUS);
  let sleepSnapshot = $state(INITIAL_SLEEP);
  $effect(() => sleep.subscribe((next) => (sleepSnapshot = next)));

  function ask(next: DetailsConfirmation): void {
    // The delete of an agent with a worktree asks its own question, which
    // is also the confirmation (0010, FR-005).
    const asksAboutWorktree = next.kind === "delete" && agent.worktree != null;
    if (needsConfirmation(next) && !asksAboutWorktree) confirmation = next;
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

<section aria-labelledby="details-heading" class="flex flex-col gap-6">
  <header class="flex flex-col gap-2">
    <h3 id="details-heading" class="text-lg font-semibold text-fg">Details</h3>
    <dl
      class="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-sm text-fg"
    >
      <dt class="font-medium">Status</dt>
      <dd>
        <!-- A live region, so a screen reader hears "Stopping" at once. -->
        <span role="status">{shownStatusText(agent, isStopping)}</span>
      </dd>
      {#if sourceText !== null}
        <dt class="font-medium">Status source</dt>
        <dd>{sourceText}</dd>
      {/if}
      {#if isOnHold}
        <dt class="font-medium">Hold</dt>
        <dd>{AGENT_ON_HOLD_TEXT}{holdNote === null ? "" : `. ${holdNote}`}</dd>
      {/if}
      <dt class="font-medium">Command</dt>
      <dd class="break-all">{agent.command}</dd>
      <dt class="font-medium">Working folder</dt>
      <dd class="break-all">{agent.working_folder ?? "The project folder"}</dd>
      {#if projectName !== null}
        <dt class="font-medium">Project</dt>
        <dd>{projectName}</dd>
      {/if}
      {#if agent.temp}
        <dt class="font-medium">Temp</dt>
        <dd class="break-words">
          {agent.temp.objective}
          <span class="block text-mut">
            Created by {creatorName}
          </span>
        </dd>
      {/if}
      {#if agent.worktree}
        <dt class="font-medium">Branch</dt>
        <dd class="break-all">{agent.worktree.branch}</dd>
        <dt class="font-medium">Base</dt>
        <dd class="break-all">{agent.worktree.base}</dd>
        <dt class="font-medium">Worktree folder</dt>
        <dd class="break-all">{agent.worktree.folder}</dd>
      {/if}
    </dl>
    <TaskEditor task={agent.task ?? null} {isBusy} onsave={onsavetask} />
    {#if statusDetail !== null}
      <p class="rounded-md border border-line bg-s1 p-3 text-sm text-fg">
        <strong>Last message:</strong>
        {statusDetail}
      </p>
    {/if}
    <div class="flex flex-wrap gap-3">
      {#if isAsleep}
        <Button
          disabled={isWakeBusy(sleepSnapshot.wakes[agent.id])}
          onclick={() => void sleep.wake(agent.id)}
        >
          Wake
        </Button>
      {:else if !isRunning}
        <Button disabled={isBusy} onclick={onstart}>Start agent</Button>
      {/if}
      <Button
        variant="secondary"
        disabled={isBusy}
        onclick={() => ask({ kind: "new_task", isRunning })}
      >
        Start new task
      </Button>
      <Button variant="secondary" onclick={onsaveastemplate}>
        Save as template
      </Button>
      <Button
        variant="secondary"
        disabled={isBusy}
        onclick={() => ask({ kind: "delete" })}
      >
        Delete agent
      </Button>
    </div>
  </header>

  {#if details.phase === "loading"}
    <p role="status" class="text-mut">Loading the agent's details.</p>
  {:else if details.phase === "failed"}
    <FailureMessage
      lead="The details did not load."
      message={details.failure ?? ""}
    />
    <div><Button variant="secondary" onclick={onretry}>Try again</Button></div>
  {:else}
    <SessionList
      sessions={details.sessions}
      {isBusy}
      oncontinue={(sessionId) =>
        ask({ kind: "continue", sessionId, isRunning })}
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
