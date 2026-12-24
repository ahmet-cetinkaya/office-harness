<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- One item in full: agent and project, question, choices, actions, and last
  the document (0107/FR-006). -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { visibleText } from "../../agent";
  import { decisionText } from "../models/confirmation";
  import {
    choiceIntoDraft,
    NO_PROJECT_NAME,
    type ViewEntry,
  } from "../models/needs-you-view";
  import { createArrivalGuard } from "../state/arrival-guard";
  import type {
    AnswerOutcome,
    NeedsYouController,
  } from "../state/needs-you-controller";
  import type { NeedsYouScreen } from "../state/needs-you-screen.svelte";
  import ItemDocumentFrame from "./item-document-frame.svelte";
  import NeedsYouAnswerField from "./needs-you-answer-field.svelte";
  import NeedsYouAnswerState from "./needs-you-answer-state.svelte";

  interface Props {
    /** The caller keys the component by the entry's key. */
    entry: ViewEntry;
    /** False once the shown item changed or left (FR-011). */
    isCurrent: boolean;
    screen: NeedsYouScreen;
    controller: NeedsYouController;
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Runs an action and moves on when `outcomeOf` names an outcome. */
    act: <Result>(
      run: () => Promise<Result>,
      outcomeOf: (result: Result) => string | null,
    ) => Promise<Result>;
  }

  let { entry, isCurrent, screen, controller, onopen, act }: Props = $props();

  const guard = createArrivalGuard(() => performance.now());

  const name = $derived(
    entry.type === "item" ? entry.row.agentName : entry.row.askerName,
  );
  const documentOf = $derived(entry.row.document);
  const isAnswering = $derived(screen.isAnswering(entry.agentId));

  // The controller keeps the drafts; this copy makes a change show at once.
  let draft = $state("");
  let decisionFailure = $state<string | null>(null);
  let dismissFailure = $state<string | null>(null);
  let isDeciding = $state(false);
  let root = $state<HTMLElement | null>(null);
  let heading = $state<HTMLHeadingElement | null>(null);

  // A field that was left open takes no focus when the item shows again.
  let shouldFocusField = $state(false);

  function openField(): void {
    shouldFocusField = true;
    screen.openAnswer(entry.agentId);
  }

  async function cancelAnswer(): Promise<void> {
    screen.closeAnswer(entry.agentId);
    await tick();
    root?.querySelector<HTMLElement>("[data-answer-action] button")?.focus();
  }

  onMount(() => {
    draft = controller.draftOf(entry.agentId);
    // The next item after an action takes the focus, never on a decision.
    if (!screen.takeFocusRequest()) return;
    const answer = root?.querySelector<HTMLElement>(
      "[data-answer-action] textarea, [data-answer-action] button",
    );
    (answer ?? heading)?.focus();
  });

  function setDraft(text: string): void {
    draft = text;
    controller.setDraft(entry.agentId, text);
  }

  // The undelivered text is offered again when the field has no draft.
  function openAnswer(): void {
    if (entry.type !== "item") return;
    const { undeliveredText } = entry.row.answer;
    if (draft === "" && undeliveredText !== null) setDraft(undeliveredText);
    openField();
  }

  function pick(choice: string, offered: readonly string[]): void {
    const known = screen.noteChoices(entry.agentId, offered);
    setDraft(choiceIntoDraft(draft, choice, known));
    openField();
    root
      ?.querySelector<HTMLTextAreaElement>("[data-answer-action] textarea")
      ?.focus();
  }

  function send(text: string): Promise<AnswerOutcome> {
    if (entry.type !== "item") throw new Error("no answer for a request");
    const { row } = entry;
    return act(
      () => controller.answer(row.agentId, text, row.answer.shown, () => false),
      (outcome) => {
        if (outcome.kind === "refused") return null;
        screen.closeAnswer(row.agentId);
        return `Answer to ${row.agentName} sent.`;
      },
    );
  }

  async function decide(isAccepted: boolean): Promise<void> {
    if (!guard.accepts() || entry.type !== "confirmation") return;
    const { row } = entry;
    decisionFailure = null;
    isDeciding = true;
    const outcome = await act(
      () => controller.confirm(row.itemId, isAccepted),
      (result) =>
        result.kind === "refused" ? null : decisionText(row, result),
    );
    isDeciding = false;
    if (outcome.kind === "refused") decisionFailure = outcome.message;
  }

  async function dismiss(): Promise<void> {
    if (!guard.accepts() || entry.type !== "item") return;
    const { row } = entry;
    dismissFailure = await act(
      () => controller.dismiss(row.agentId, row.answer.shown.eventId),
      (result) =>
        result === null ? `Item of ${row.agentName} dismissed.` : null,
    );
  }

  const onpointerdown = () => guard.press();
  const onkeydown = (event: KeyboardEvent) => {
    if (event.key === "Enter" || event.key === " ") guard.press(event.repeat);
  };
</script>

<div bind:this={root} class="flex flex-col gap-3">
  <h2
    bind:this={heading}
    tabindex="-1"
    data-detail-heading
    data-region-focus
    class="flex flex-wrap gap-x-2 font-bold"
  >
    <span class="font-mono">{name}</span>
    <span class="text-acc">
      {entry.type === "item" ? entry.row.event : entry.row.actionText}
    </span>
    <span class="font-normal text-mut"
      >{entry.projectName ?? NO_PROJECT_NAME} · {entry.row.wait}</span
    >
  </h2>

  {#if entry.type === "item"}
    {@const row = entry.row}
    {#if row.report !== null}
      <!-- One block, so that no line of the agent reads as words of the office. -->
      <p
        data-part="report-text"
        class="border-l-2 border-line pl-3 break-words whitespace-pre-line"
      >
        {visibleText(row.report.text)}
      </p>
    {/if}
    {#if row.choices.length > 0}
      <ul aria-label="Choices" class="flex flex-wrap gap-2">
        {#each row.choices as choice, index (index)}
          <li class="min-w-0">
            {#if row.answer.isOffered}
              <Button
                variant="secondary"
                size="compact"
                onclick={() => pick(choice, row.choices)}
                ><span class="[overflow-wrap:anywhere]">{choice}</span></Button
              >
            {:else}
              <span class="[overflow-wrap:anywhere]">{choice}</span>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    <NeedsYouAnswerState
      {row}
      canPutInField={row.answer.isOffered && draft !== ""}
      onputinfield={(text) => {
        setDraft(text);
        openField();
      }}
    />
    <div class="flex flex-wrap items-start gap-2">
      {#if row.answer.isOffered}
        <div
          data-answer-action
          class="flex flex-col {isAnswering ? 'w-full' : ''}"
        >
          {#if isAnswering}
            <NeedsYouAnswerField
              {row}
              {draft}
              ondraft={setDraft}
              onsend={send}
              onclose={() => void cancelAnswer()}
              hasFocusOnOpen={shouldFocusField}
            />
          {:else}
            <Button size="compact" onclick={openAnswer}>
              <span aria-hidden="true">Answer</span>
              <span class="sr-only">Answer {name}</span>
            </Button>
          {/if}
        </div>
      {/if}
      <Button
        variant="secondary"
        size="compact"
        onclick={(event) => onopen(entry.agentId, event.currentTarget)}
      >
        <span aria-hidden="true">Open terminal</span>
        <span class="sr-only">Open terminal of {name}</span>
      </Button>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <span {onpointerdown} {onkeydown}>
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void dismiss()}
        >
          <span aria-hidden="true">Dismiss</span>
          <span class="sr-only">Dismiss {name}</span>
        </Button>
      </span>
    </div>
  {:else}
    {@const request = entry.row}
    {#each request.alsoLines as line (line)}
      <p class="break-words">{line}</p>
    {/each}
    {#if request.secretText !== null}
      <p class="break-words">{request.secretText}</p>
    {/if}
    {#each request.changes as changed (changed.field)}
      <p class="break-words">
        Change of {changed.field}:
        <span class="text-mut">now</span>
        <span class="font-mono break-all">{changed.current}</span>,
        <span class="text-mut">new</span>
        <span class="font-mono break-all">{changed.next}</span>
      </p>
    {/each}
    {#each request.grantValues as value (value.label)}
      <p class="break-words">
        {value.label}:
        <span class="font-mono break-all">{value.value}</span>
        {#if value.mark !== null}
          <span class="font-medium">({value.mark})</span>
        {/if}
      </p>
    {/each}
    <p class="break-words" data-confirmation-state={request.itemId}>
      State: {request.stateText}
    </p>
    <div class="flex flex-wrap gap-2">
      {#if request.isOpen}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span class="flex gap-2" {onpointerdown} {onkeydown}>
          <Button
            size="compact"
            disabled={isDeciding}
            onclick={() => void decide(true)}
          >
            <span aria-hidden="true">Accept</span>
            <span class="sr-only">Accept the request of {name}</span>
          </Button>
          <Button
            variant="secondary"
            size="compact"
            disabled={isDeciding}
            onclick={() => void decide(false)}
          >
            <span aria-hidden="true">Decline</span>
            <span class="sr-only">Decline the request of {name}</span>
          </Button>
        </span>
      {/if}
      <Button
        variant="secondary"
        size="compact"
        onclick={(event) => onopen(entry.agentId, event.currentTarget)}
      >
        <span aria-hidden="true">Open terminal</span>
        <span class="sr-only">Open terminal of {name}</span>
      </Button>
    </div>
  {/if}
  {#if decisionFailure !== null}
    <FailureMessage
      lead="The decision was not made."
      message={decisionFailure}
    />
  {/if}
  {#if dismissFailure !== null}
    <FailureMessage lead="The item did not leave." message={dismissFailure} />
  {/if}
  {#if documentOf !== null}
    {#key documentOf.id}
      <ItemDocumentFrame
        document={documentOf}
        authorName={name}
        {isCurrent}
        read={controller.readDocument}
      />
    {/key}
  {/if}
</div>
