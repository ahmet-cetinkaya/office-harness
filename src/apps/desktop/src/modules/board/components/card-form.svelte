<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { FieldFailure } from "../../../core/api";
  import { COLUMNS, type CardStatus } from "../models/board";
  import type { CardDraft, CreateOutcome } from "../state/board-controller";

  interface Props {
    /** The column the new card starts in. */
    initialStatus?: CardStatus;
    /** The board's spoken result, which this dialog speaks while it is open. */
    announcement: string | null;
    announcementCount: number;
    onsave: (draft: CardDraft, requestKey: string) => Promise<CreateOutcome>;
    onclose: () => void;
  }

  let {
    initialStatus = "todo",
    announcement,
    announcementCount,
    onsave,
    onclose,
  }: Props = $props();

  const uid = $props.id();
  const NOT_CONFIRMED_HINT =
    "The card may have been saved. Save again to check: a repeated save keeps one card.";

  // svelte-ignore state_referenced_locally
  let values = $state<CardDraft>({
    title: "",
    note: "",
    status: initialStatus,
  });
  // Made when the form opens, so a repeated save keeps one card (0028/FR-005).
  let requestKey = $state(crypto.randomUUID());
  // The text of the last save that did not work; an edit after it is a new card.
  let failedWith = $state<{ title: string; note: string } | null>(null);
  let problems = $state<FieldFailure[]>([]);
  let message = $state<string | null>(null);
  let isSaving = $state(false);

  const statusOptions = COLUMNS.map((column) => ({
    value: column.status,
    label: column.label,
  }));
  const errorId = (field: string): string | undefined =>
    problems.some((item) => item.field === field)
      ? `${uid}-error-${field}`
      : undefined;

  function isEditedSinceFailure(): boolean {
    return (
      failedWith !== null &&
      (failedWith.title !== values.title || failedWith.note !== values.note)
    );
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (isEditedSinceFailure()) requestKey = crypto.randomUUID();
    message = null;
    problems = [];
    isSaving = true;
    const outcome = await onsave({ ...values }, requestKey);
    isSaving = false;
    if (outcome.saved) {
      onclose();
      return;
    }
    failedWith = { title: values.title, note: values.note };
    problems = outcome.problems;
    message = outcome.isNotConfirmed
      ? `${outcome.message} ${NOT_CONFIRMED_HINT}`
      : outcome.message;
  }
</script>

<Dialog title="New card" {onclose}>
  <Announcer role="status" {announcement} count={announcementCount} />
  <form class="flex flex-col gap-4" onsubmit={submit} novalidate>
    {#if problems.length > 0}
      <div
        class="rounded-md border border-red-700 bg-red-50 p-3 text-sm text-red-900"
      >
        <strong>The card was not saved.</strong>
        <ul class="mt-1 list-disc pl-5">
          {#each problems as item (item.field + item.rule)}
            <li id={`${uid}-error-${item.field}`}>
              {item.field}
              {item.message}
            </li>
          {/each}
        </ul>
      </div>
    {:else if message !== null}
      <FailureMessage
        lead="The card was not saved."
        {message}
        isAnnounced={false}
      />
    {/if}

    <TextField
      label="Title"
      errorId={errorId("title")}
      bind:value={values.title}
    />
    <TextField
      label="Note"
      isMultiline
      errorId={errorId("note")}
      bind:value={values.note}
    />
    <SelectField
      label="Column"
      options={statusOptions}
      bind:value={values.status}
    />

    <div class="flex flex-wrap gap-3">
      <Button type="submit" disabled={isSaving}>Save card</Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </div>
  </form>
</Dialog>
