<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { VIEW_BODY_CLASS } from "$shared/ui/view-body-class";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import { ConfirmDialog, type Agent } from "../../agent";
  import {
    draftOf,
    changerText,
    dueText,
    emptyDraft,
    lastRunText,
    leadOptions,
    makerText,
    NO_SCHEDULES_TEXT,
    offReasonText,
    repeatWords,
    reviewedScopeText,
    rowDescription,
    rowName,
    switchText,
    targetText,
    type Schedule,
    type ScheduleDraft,
    type TeamsWithLeads,
  } from "../models/schedule";
  import {
    INITIAL_SCHEDULES,
    type HistorySnapshot,
    type SaveOutcome,
    type SchedulesController,
  } from "../state/schedules-controller";
  import ScheduleForm from "../components/schedule-form.svelte";
  import ScheduleHistory from "../components/schedule-history.svelte";

  interface Props {
    controller: SchedulesController;
    agents: readonly Pick<Agent, "id" | "name">[];
    /** The teams, whose leads a new temp can be made under. */
    tree: TeamsWithLeads;
    /** Opens a running temp in the agent region; the control is its origin. */
    onopenagent: (agentId: string, control: HTMLElement) => void;
    /** Opens the Temps view, where a temp that ended keeps its entry. */
    onopentemps: () => void;
    /** A schedule to bring into view when the list opens, by name. */
    highlightName?: string | null;
  }

  let {
    controller,
    agents,
    tree,
    onopenagent,
    onopentemps,
    highlightName = null,
  }: Props = $props();

  const DELETE_BODY =
    "Its history goes. The action record of its past runs stays, and a directive that is already waiting for the target stays too.";

  const uid = $props.id();
  const HEADING_ID = `${uid}-schedules`;

  let snapshot = $state(INITIAL_SCHEDULES);
  let history = $state<HistorySnapshot | null>(null);
  let form = $state<{
    title: string;
    scheduleId: string | null;
    /** The version that the form was opened on; null for a new schedule. */
    version: number | undefined;
    draft: ScheduleDraft;
  } | null>(null);
  let deleteTarget = $state<Schedule | null>(null);
  let body = $state<HTMLElement | null>(null);
  let hasScrolledToName = false;

  $effect(() => controller.subscribe((next) => (snapshot = next)));
  $effect(() => controller.subscribeHistory((next) => (history = next)));
  onMount(() => void controller.open());
  onDestroy(() => controller.close());

  // A notification names its schedule: the row scrolls into view, and the
  // focus stays where it is.
  $effect(() => {
    if (snapshot.phase !== "ready" || hasScrolledToName) return;
    hasScrolledToName = true;
    const rows = body?.querySelectorAll<HTMLElement>("article") ?? [];
    for (const row of rows) {
      if (row.dataset.name === highlightName) row.scrollIntoView?.();
    }
  });

  const leads = $derived(leadOptions(tree, agents));
  const isRunningTemp = (tempId: string): boolean =>
    agents.some((agent) => agent.id === tempId);

  function openNew(): void {
    form = {
      title: "New schedule",
      scheduleId: null,
      version: undefined,
      draft: emptyDraft(agents[0]?.id ?? "", leads[0]?.value ?? ""),
    };
  }

  function openEdit(schedule: Schedule): void {
    form = {
      title: `Edit ${schedule.name}`,
      scheduleId: schedule.id,
      version: schedule.version,
      draft: draftOf(schedule),
    };
  }

  async function save(draft: ScheduleDraft): Promise<SaveOutcome> {
    const outcome = await controller.save(
      draft,
      form?.scheduleId ?? null,
      form?.version,
    );
    if (outcome.saved) form = null;
    return outcome;
  }

  async function confirmDelete(): Promise<void> {
    if (deleteTarget === null) return;
    const { id } = deleteTarget;
    deleteTarget = null;
    await controller.remove(id);
    await tick();
    document.getElementById(HEADING_ID)?.focus();
  }

  const historySchedule = $derived(
    snapshot.schedules.find((item) => item.id === history?.scheduleId) ?? null,
  );

  const FIELDS_CLASS =
    "grid grid-cols-[max-content_1fr] gap-x-3 gap-y-0.5 text-ui text-fg";
</script>

<div bind:this={body} class="flex flex-col">
  <ViewHeader headingId={HEADING_ID} title="Schedules">
    {#snippet actions()}
      <Button size="compact" onclick={openNew}>New schedule</Button>
    {/snippet}
  </ViewHeader>
  <div class={VIEW_BODY_CLASS}>
    {#if snapshot.phase === "loading"}
      <p role="status" class="text-ui text-mut">Loading the schedules.</p>
    {/if}
    {#if snapshot.failure !== null}
      <FailureMessage
        lead="The schedules did not load."
        message={snapshot.failure}
      />
    {/if}
    {#if snapshot.actionFailure !== null}
      <FailureMessage
        lead="The request was refused."
        message={snapshot.actionFailure}
      />
    {/if}

    <section aria-labelledby={HEADING_ID} class="flex flex-col gap-2">
      {#if snapshot.phase === "ready" && snapshot.schedules.length === 0}
        <p class="text-ui text-mut">{NO_SCHEDULES_TEXT}</p>
      {/if}
      <ul class="flex flex-col gap-2">
        {#each snapshot.schedules as schedule (schedule.id)}
          {@const rowId = `${uid}-row-${schedule.id}`}
          {@const last = snapshot.lastRuns[schedule.id] ?? null}
          {@const reason = offReasonText(schedule)}
          <li>
            <article
              class="rounded-[10px] border border-hair p-3"
              data-name={schedule.name}
              aria-label={rowName(schedule)}
              aria-describedby={`${rowId}-description`}
            >
              <h4 class="text-ui font-semibold break-words text-fg">
                {schedule.name}
              </h4>
              <p id={`${rowId}-description`} class="sr-only">
                {rowDescription(schedule, targetText(schedule, agents), last)}
              </p>
              <dl class={FIELDS_CLASS}>
                <dt class="font-medium">Target</dt>
                <dd class="break-words">{targetText(schedule, agents)}</dd>
                <dt class="font-medium">Action</dt>
                <dd class="break-words">{schedule.text}</dd>
                {#if schedule.memory_scope}
                  <dt class="font-medium">Reviews</dt>
                  <dd class="break-words">
                    {reviewedScopeText(schedule.memory_scope)}
                  </dd>
                {/if}
                <dt class="font-medium">Repeat</dt>
                <dd>{repeatWords(schedule.repeat)}</dd>
                <dt class="font-medium">Made by</dt>
                <dd class="break-words">{makerText(schedule.maker)}</dd>
                <dt class="font-medium">Last changed by</dt>
                <dd class="break-words">
                  {changerText(schedule.last_changer)}
                </dd>
                <dt class="font-medium">Switch</dt>
                <dd>{switchText(schedule)}</dd>
                <dt class="font-medium">Next run</dt>
                <dd>{dueText(schedule.next_due)}</dd>
                <dt class="font-medium">Last run</dt>
                <dd>{lastRunText(last)}</dd>
                {#if schedule.last_temp}
                  {@const temp = schedule.last_temp}
                  <dt class="font-medium">Last temp</dt>
                  <dd class="flex flex-wrap items-center gap-2 break-words">
                    <span>{temp.name}</span>
                    {#if isRunningTemp(temp.id)}
                      <Button
                        size="compact"
                        variant="secondary"
                        onclick={(event) =>
                          onopenagent(temp.id, event.currentTarget)}
                      >
                        Open {temp.name}
                      </Button>
                    {:else if snapshot.finishedTempIds.includes(temp.id)}
                      <Button
                        variant="secondary"
                        size="compact"
                        onclick={onopentemps}
                      >
                        Open finished entry of {temp.name}
                      </Button>
                    {/if}
                  </dd>
                {/if}
                {#if schedule.last_missed !== null}
                  <dt class="font-medium">Last missed</dt>
                  <dd>{dueText(schedule.last_missed)}</dd>
                {/if}
              </dl>
              {#if reason !== null}
                <p class="mt-1 text-ui font-medium text-bad">{reason}</p>
              {/if}
              <div class="mt-2 flex flex-wrap gap-1">
                <Button
                  variant="secondary"
                  size="compact"
                  onclick={() => openEdit(schedule)}
                >
                  Edit<span class="sr-only"> {schedule.name}</span>
                </Button>
                <Button
                  size="compact"
                  variant="secondary"
                  onclick={() =>
                    void controller.switchTo(schedule.id, !schedule.on)}
                >
                  Switch {schedule.on ? "off" : "on"}<span class="sr-only">
                    {schedule.name}</span
                  >
                </Button>
                <Button
                  size="compact"
                  variant="secondary"
                  onclick={() => void controller.runNow(schedule.id)}
                >
                  Run now<span class="sr-only"> {schedule.name}</span>
                </Button>
                <Button
                  size="compact"
                  variant="secondary"
                  onclick={() => void controller.openHistory(schedule.id)}
                >
                  History<span class="sr-only"> of {schedule.name}</span>
                </Button>
                <Button
                  size="compact"
                  variant="outline-danger"
                  onclick={() => (deleteTarget = schedule)}
                >
                  Delete<span class="sr-only"> {schedule.name}</span>
                </Button>
              </div>
            </article>
          </li>
        {/each}
      </ul>
    </section>
  </div>
</div>

{#if form !== null}
  <ScheduleForm
    title={form.title}
    draft={form.draft}
    {agents}
    {leads}
    onsave={save}
    onclose={() => (form = null)}
  />
{/if}

{#if history !== null && historySchedule !== null}
  <ScheduleHistory
    schedule={historySchedule}
    {history}
    onclose={() => controller.closeHistory()}
  />
{/if}

{#if deleteTarget !== null}
  <ConfirmDialog
    text={{
      title: `Delete ${deleteTarget.name}?`,
      body: DELETE_BODY,
      confirmLabel: "Delete schedule",
      isDestructive: true,
    }}
    onconfirm={() => void confirmDelete()}
    oncancel={() => (deleteTarget = null)}
  />
{/if}
