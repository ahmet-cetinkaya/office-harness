<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { keepFocusFrom } from "$shared/ui/lost-focus";
  import { VIEW_ROWS_CLASS } from "$shared/ui/view-body-class";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import {
    decisionText,
    mergeEntries,
    type ConfirmationRow,
  } from "../models/confirmation";
  import {
    EMPTY_TEXT,
    type NeedsYouRow,
    type ShownItemState,
  } from "../models/needs-you";
  import type {
    AnswerOutcome,
    ConfirmOutcome,
    DismissFailure,
  } from "../state/needs-you-controller";
  import type { Agent } from "../../agent";
  import NeedsYouAnswerField from "./needs-you-answer-field.svelte";
  import NeedsYouAnswerState from "./needs-you-answer-state.svelte";

  interface Props {
    rows: NeedsYouRow[];
    /** The confirmation items of agents, each with Accept and Decline (0074). */
    confirmations: ConfirmationRow[];
    /** The number of items, as text beside the heading (FR-009). */
    count: number;
    /** Why the jump has no keys, while another shortcut holds them. */
    jumpOffText: string | null;
    /** The agents of the office, for the character before each name. */
    agents: readonly Agent[];
    /** Opens the item's agent in the agent region; the control is its origin. */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** The drawing of an agent's character, which the shell owns. */
    character: Snippet<[Agent]>;
    /** The wait text in the few characters a row has room for. */
    shortWait: (wait: string) => string;
    ondismiss: (agentId: string) => Promise<DismissFailure>;
    /** Sends an answer with the item state its field showed. */
    onanswer: (
      agentId: string,
      text: string,
      shown: ShownItemState,
    ) => Promise<AnswerOutcome>;
    /** The text an agent's field held when it last closed; empty when none. */
    draftOf: (agentId: string) => string;
    ondraft: (agentId: string, text: string) => void;
    /** Accepts or declines a confirmation item. */
    onconfirm: (itemId: string, isAccepted: boolean) => Promise<ConfirmOutcome>;
  }

  let {
    rows,
    confirmations,
    count,
    jumpOffText,
    agents,
    onopen,
    character,
    shortWait,
    ondismiss,
    onanswer,
    draftOf,
    ondraft,
    onconfirm,
  }: Props = $props();

  const HEADING_ID = "needs-you-heading";

  const WHOLE_REPORT_TEXT = "Show the whole report";
  const LESS_REPORT_TEXT = "Show less";

  let expandedAgentIds = $state<string[]>([]);
  let clippedAgentIds = $state<string[]>([]);
  let failure = $state<DismissFailure>(null);
  let heading = $state<HTMLElement | null>(null);
  let root = $state<HTMLElement | null>(null);
  let answeringAgentIds = $state<string[]>([]);
  // The controller keeps the drafts; this copy makes a change show at once.
  let drafts = $state<Record<string, string>>({});

  const entries = $derived(mergeEntries(rows, confirmations));
  const entryKey = (entry: (typeof entries)[number]) =>
    entry.type === "item"
      ? entry.row.agentId
      : `confirmation:${entry.row.itemId}`;

  // An item can go by itself, or lose its Answer action, with focus in it.
  $effect.pre(() => {
    void entries;
    void keepFocusFrom(root, () => heading);
  });

  let decidingItemIds = $state<string[]>([]);
  let confirmFailures = $state<Record<string, string>>({});

  // The server lists only open items, so the decided item leaves the list at
  // once. Its outcome stays as text in a live region, and focus moves to the
  // heading, as it does after a dismiss.
  let decisionNotice = $state<string | null>(null);

  async function decide(row: ConfirmationRow, isAccepted: boolean) {
    decidingItemIds = [...decidingItemIds, row.itemId];
    const outcome = await onconfirm(row.itemId, isAccepted);
    decidingItemIds = decidingItemIds.filter((known) => known !== row.itemId);
    if (outcome.kind === "refused") {
      confirmFailures[row.itemId] = outcome.message;
      return;
    }
    delete confirmFailures[row.itemId];
    decisionNotice = decisionText(row, outcome);
    await tick();
    heading?.focus();
  }

  const agentById = $derived(new Map(agents.map((agent) => [agent.id, agent])));

  const reportId = (agentId: string) => `needs-you-report-${agentId}`;
  const isExpanded = (agentId: string) => expandedAgentIds.includes(agentId);

  const isClipped = (agentId: string) => clippedAgentIds.includes(agentId);

  function setClipped(agentId: string, isClippedNow: boolean): void {
    if (isClipped(agentId) === isClippedNow) return;
    clippedAgentIds = isClippedNow
      ? [...clippedAgentIds, agentId]
      : clippedAgentIds.filter((known) => known !== agentId);
  }

  // The clamp cuts by lines, not characters: only the browser knows whether a
  // report wraps past them, and that changes with the width and the zoom.
  // The report text is a parameter: a longer text under the same clamp keeps
  // the box size, so no resize is seen and the text change re-measures.
  function watchClipping(
    node: HTMLElement,
    { agentId }: { agentId: string; reportText: string },
  ) {
    const measure = () =>
      setClipped(agentId, node.scrollHeight > node.clientHeight);
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    measure();
    return {
      update: measure,
      destroy() {
        observer.disconnect();
        setClipped(agentId, false);
      },
    };
  }

  function toggleReport(agentId: string): void {
    expandedAgentIds = isExpanded(agentId)
      ? expandedAgentIds.filter((known) => known !== agentId)
      : [...expandedAgentIds, agentId];
  }

  const draftOfAgent = (agentId: string) => drafts[agentId] ?? draftOf(agentId);
  const isAnswering = (agentId: string) => answeringAgentIds.includes(agentId);

  function setDraft(agentId: string, text: string): void {
    drafts[agentId] = text;
    ondraft(agentId, text);
  }

  // The undelivered text is offered again when the field has no draft.
  function openAnswer(row: NeedsYouRow): void {
    if (
      draftOfAgent(row.agentId) === "" &&
      row.answer.undeliveredText !== null
    ) {
      setDraft(row.agentId, row.answer.undeliveredText);
    }
    answeringAgentIds = [...answeringAgentIds, row.agentId];
  }

  function closeAnswer(agentId: string): void {
    answeringAgentIds = answeringAgentIds.filter((known) => known !== agentId);
  }

  async function cancelAnswer(agentId: string): Promise<void> {
    closeAnswer(agentId);
    await tick();
    answerAction(agentId)?.focus();
  }

  function putInField(row: NeedsYouRow, text: string): void {
    setDraft(row.agentId, text);
    if (!isAnswering(row.agentId)) openAnswer(row);
  }

  // The Answer button, or the field when the person left it open.
  function answerAction(agentId: string): HTMLElement | null {
    const item = root?.querySelector(
      `[data-answer-action="${CSS.escape(agentId)}"]`,
    );
    return item?.querySelector<HTMLElement>("textarea, button") ?? null;
  }

  // The sent item's field is gone and its Answer action too, so focus would
  // fall to the page: it moves to the next item's Answer action, or to the
  // heading when no item is left (0055 D12).
  async function send(row: NeedsYouRow, text: string): Promise<AnswerOutcome> {
    const outcome = await onanswer(row.agentId, text, row.answer.shown);
    if (outcome.kind === "refused") return outcome;
    drafts[row.agentId] = "";
    closeAnswer(row.agentId);
    await tick();
    const target =
      outcome.focusAgentId === null ? null : answerAction(outcome.focusAgentId);
    (target ?? heading)?.focus();
    return outcome;
  }

  // The dismissed row's button is gone, so focus would fall to the page.
  async function dismiss(agentId: string): Promise<void> {
    const request = ondismiss(agentId);
    heading?.focus();
    failure = await request;
  }
</script>

<section bind:this={root} aria-labelledby={HEADING_ID} class="flex flex-col">
  <ViewHeader bind:heading headingId={HEADING_ID} title="Needs you" {count} />
  <div class={VIEW_ROWS_CLASS}>
    {#if jumpOffText !== null}
      <p class="px-3 pt-2 text-ui text-fg">{jumpOffText}</p>
    {/if}
    <p
      role="status"
      class={decisionNotice === null ? "sr-only" : "px-3 pt-2 text-ui text-fg"}
    >
      {decisionNotice}
    </p>
    {#if failure !== null}
      <div class="px-3 pt-2">
        <FailureMessage lead="The item did not leave." message={failure} />
      </div>
    {/if}
    {#if entries.length === 0}
      <p class="px-3 pt-2 text-ui text-mut">{EMPTY_TEXT}</p>
    {:else}
      <!-- The room above and below, also after a scroll, keeps the focus mark of
    the first and the last row whole. -->
      <ul class="flex max-h-72 scroll-py-1 flex-col overflow-y-auto py-1">
        {#each entries as entry (entryKey(entry))}
          {#if entry.type === "confirmation"}
            {@const confirmation = entry.row}
            {@const asker = agentById.get(confirmation.askerId)}
            <li class="border-b border-hair last:border-b-0">
              <div
                role="group"
                aria-label={confirmation.label}
                class="flex flex-col gap-1 px-3 py-1 text-ui text-fg hover:bg-s2"
              >
                <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                  {#if asker !== undefined}
                    <span class="block w-5 shrink-0">
                      {@render character(asker)}
                    </span>
                  {/if}
                  <span class="font-mono font-medium">
                    {confirmation.askerName}
                  </span>
                  <span class="text-acc">{confirmation.actionText}</span>
                  <span aria-hidden="true" class="ml-auto text-xs text-mut"
                    >{shortWait(confirmation.wait)}</span
                  >
                  {#if asker !== undefined}
                    <Button
                      variant="secondary"
                      size="compact"
                      onclick={(event) =>
                        onopen(confirmation.askerId, event.currentTarget)}
                    >
                      <span aria-hidden="true">Open</span>
                      <span class="sr-only">Open {confirmation.askerName}</span>
                    </Button>
                  {/if}
                </div>
                {#each confirmation.alsoLines as line (line)}
                  <p class="break-words">{line}</p>
                {/each}
                {#if confirmation.secretText !== null}
                  <p class="break-words">{confirmation.secretText}</p>
                {/if}
                {#each confirmation.changes as change (change.field)}
                  <p class="break-words">
                    Change of {change.field}:
                    <span class="text-mut">now</span>
                    <span class="font-mono break-all">{change.current}</span>,
                    <span class="text-mut">new</span>
                    <span class="font-mono break-all">{change.next}</span>
                  </p>
                {/each}
                {#each confirmation.grantValues as value (value.label)}
                  <p class="break-words">
                    {value.label}:
                    <span class="font-mono break-all">{value.value}</span>
                    {#if value.mark !== null}
                      <span class="font-medium">({value.mark})</span>
                    {/if}
                  </p>
                {/each}
                <p
                  data-confirmation-state={confirmation.itemId}
                  tabindex="-1"
                  class="break-words"
                >
                  State: {confirmation.stateText}
                </p>
                {#if confirmFailures[confirmation.itemId] !== undefined}
                  <FailureMessage
                    lead="The decision was not made."
                    message={confirmFailures[confirmation.itemId]}
                  />
                {/if}
                {#if confirmation.isOpen}
                  <div class="flex flex-wrap gap-2">
                    <Button
                      size="compact"
                      disabled={decidingItemIds.includes(confirmation.itemId)}
                      onclick={() => void decide(confirmation, true)}
                    >
                      <span aria-hidden="true">Accept</span>
                      <span class="sr-only">
                        Accept the request of {confirmation.askerName}
                      </span>
                    </Button>
                    <Button
                      variant="secondary"
                      size="compact"
                      disabled={decidingItemIds.includes(confirmation.itemId)}
                      onclick={() => void decide(confirmation, false)}
                    >
                      <span aria-hidden="true">Decline</span>
                      <span class="sr-only">
                        Decline the request of {confirmation.askerName}
                      </span>
                    </Button>
                  </div>
                {/if}
              </div>
            </li>
          {:else}
            {@const row = entry.row}
            {@const agent = agentById.get(row.agentId)}
            <li class="border-b border-hair last:border-b-0">
              <div
                role="group"
                aria-label={row.label}
                aria-describedby={row.reportText === null
                  ? undefined
                  : reportId(row.agentId)}
                class="flex min-h-8 flex-col justify-center px-3 py-0.5 text-ui text-fg hover:bg-s2"
              >
                <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                  {#if agent !== undefined}
                    <span class="block w-5 shrink-0">
                      {@render character(agent)}
                    </span>
                  {/if}
                  <span class="font-mono font-medium">{row.agentName}</span>
                  <span class="text-acc">{row.event}</span>
                  {#if row.projectName !== null}
                    <span class="text-mut">project {row.projectName}</span>
                  {/if}
                  <span aria-hidden="true" class="ml-auto text-xs text-mut"
                    >{shortWait(row.wait)}</span
                  >
                  {#if agent !== undefined}
                    <Button
                      variant="secondary"
                      size="compact"
                      onclick={(event) =>
                        onopen(row.agentId, event.currentTarget)}
                    >
                      <span aria-hidden="true">Open</span>
                      <span class="sr-only">Open {row.agentName}</span>
                    </Button>
                  {/if}
                  <Button
                    variant="secondary"
                    size="compact"
                    onclick={() => void dismiss(row.agentId)}
                  >
                    <span aria-hidden="true">Dismiss</span>
                    <span class="sr-only">Dismiss {row.agentName}</span>
                  </Button>
                </div>
                {#if row.reportText !== null}
                  <span
                    id={reportId(row.agentId)}
                    use:watchClipping={{
                      agentId: row.agentId,
                      reportText: row.reportText,
                    }}
                    class={[
                      "break-words whitespace-pre-line",
                      !isExpanded(row.agentId) && "line-clamp-3",
                    ]}>{row.reportText}</span
                  >
                  {#if isExpanded(row.agentId) || isClipped(row.agentId)}
                    <button
                      type="button"
                      aria-expanded={isExpanded(row.agentId)}
                      aria-controls={reportId(row.agentId)}
                      onclick={() => toggleReport(row.agentId)}
                      class="min-h-6 self-start rounded-md px-2 text-xs font-medium text-pri underline"
                    >
                      {isExpanded(row.agentId)
                        ? LESS_REPORT_TEXT
                        : WHOLE_REPORT_TEXT}
                    </button>
                  {/if}
                {/if}
                <NeedsYouAnswerState
                  {row}
                  canPutInField={row.answer.isOffered &&
                    draftOfAgent(row.agentId) !== ""}
                  onputinfield={(text) => putInField(row, text)}
                />
                {#if row.answer.isOffered}
                  <div data-answer-action={row.agentId} class="flex flex-col">
                    {#if isAnswering(row.agentId)}
                      <NeedsYouAnswerField
                        {row}
                        draft={draftOfAgent(row.agentId)}
                        ondraft={(text) => setDraft(row.agentId, text)}
                        onsend={(text) => send(row, text)}
                        onclose={() => void cancelAnswer(row.agentId)}
                      />
                    {:else}
                      <Button
                        variant="secondary"
                        size="compact"
                        onclick={() => openAnswer(row)}
                      >
                        <span aria-hidden="true">Answer</span>
                        <span class="sr-only">Answer {row.agentName}</span>
                      </Button>
                    {/if}
                  </div>
                {/if}
              </div>
            </li>
          {/if}
        {/each}
      </ul>
    {/if}
  </div>
</section>
