<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { FieldFailure } from "../../../core/api";
  import {
    ADD_NOT_CONFIRMED_HINT,
    COLUMNS,
    EDIT_NOT_CONFIRMED_HINT,
    type Card,
    type CardEdit,
    type CardStatus,
  } from "../models/board";
  import type {
    CardDraft,
    CreateOutcome,
    DetailsOutcome,
    UpdateOutcome,
  } from "../state/board-controller";

  interface Named {
    id: string;
    name: string;
  }

  interface Props {
    /** The card to edit, as the board showed it when the form opened; none for
     * a new card. Its version is the version this form saw (0029/FR-005). */
    card?: Card;
    /** The column and project that a new card starts in. */
    initialStatus?: CardStatus;
    initialProjectId?: string | null;
    projects: Named[];
    agents: Named[];
    /** The board's live region, which this dialog holds while it is open. */
    announcer: Snippet;
    oncreate: (draft: CardDraft, requestKey: string) => Promise<CreateOutcome>;
    onupdate: (
      cardId: string,
      version: number,
      edit: CardEdit,
    ) => Promise<UpdateOutcome>;
    /** Reads the note of the card to edit. */
    onloadnote: (cardId: string) => Promise<DetailsOutcome>;
    onclose: () => void;
  }

  let {
    card,
    initialStatus = "todo",
    initialProjectId = null,
    projects,
    agents,
    announcer,
    oncreate,
    onupdate,
    onloadnote,
    onclose,
  }: Props = $props();

  const NONE = "";
  // The two links are named as the form names them; the texts keep the
  // server's own field names.
  const FIELD_LABELS: Record<string, string> = {
    project_id: "project",
    assignee_id: "assignee",
  };
  const uid = $props.id();

  // svelte-ignore state_referenced_locally
  const isEdit = card !== undefined;
  const NOT_CONFIRMED_HINT = isEdit
    ? EDIT_NOT_CONFIRMED_HINT
    : ADD_NOT_CONFIRMED_HINT;
  // A link to a project or an agent that is no longer in the office shows as
  // none, and a link that the person does not touch is never sent, so a gone
  // link never blocks a save (0029/FR-002).
  const known = (id: string | null | undefined, list: Named[]): string =>
    id !== null && id !== undefined && list.some((item) => item.id === id)
      ? id
      : NONE;
  // svelte-ignore state_referenced_locally
  const opening = {
    title: card?.title ?? "",
    note: "",
    status: card?.status ?? initialStatus,
    project: known(
      card === undefined ? initialProjectId : card.projectId,
      projects,
    ),
    assignee: known(card?.assigneeId, agents),
  };

  let values = $state({ ...opening });
  // The note of a card to edit is read when the form opens (0027 D6).
  let isNoteLoading = $state(isEdit);
  let noteFailure = $state<string | null>(null);
  $effect(() => {
    if (card === undefined) return;
    void onloadnote(card.id).then((read) => {
      isNoteLoading = false;
      if ("failure" in read) {
        noteFailure = read.failure;
        return;
      }
      opening.note = read.card.note;
      values.note = read.card.note;
    });
  });

  // Made when the form opens, so a repeated save keeps one card (0028/FR-005).
  let requestKey = $state(crypto.randomUUID());
  // The fields of the last save that did not work; a change of any field
  // after it is a new card.
  let failedWith = $state<typeof opening | null>(null);
  let problems = $state<FieldFailure[]>([]);
  let message = $state<string | null>(null);
  let isSaving = $state(false);

  const statusOptions = COLUMNS.map((column) => ({
    value: column.status,
    label: column.label,
  }));
  const projectOptions = $derived([
    { value: NONE, label: "No project" },
    ...projects.map((item) => ({ value: item.id, label: item.name })),
  ]);
  const assigneeOptions = $derived([
    { value: NONE, label: "No assignee" },
    ...agents.map((item) => ({ value: item.id, label: item.name })),
  ]);
  const errorId = (field: string): string | undefined =>
    problems.some((item) => item.field === field)
      ? `${uid}-error-${field}`
      : undefined;
  const orNull = (value: string): string | null =>
    value === NONE ? null : value;

  function isEditedSinceFailure(): boolean {
    return (
      failedWith !== null &&
      (Object.keys(opening) as (keyof typeof opening)[]).some(
        (field) => failedWith?.[field] !== values[field],
      )
    );
  }

  /** The fields that differ from what the form opened with, and no others. */
  function changes(): CardEdit {
    const edit: CardEdit = {};
    if (values.title !== opening.title) edit.title = values.title;
    if (values.note !== opening.note) edit.note = values.note;
    if (values.status !== opening.status) edit.status = values.status;
    if (values.project !== opening.project) {
      edit.projectId = orNull(values.project);
    }
    if (values.assignee !== opening.assignee) {
      edit.assigneeId = orNull(values.assignee);
    }
    return edit;
  }

  function showFailure(outcome: {
    problems: FieldFailure[];
    message: string;
    isNotConfirmed: boolean;
  }): void {
    failedWith = { ...values };
    problems = outcome.problems;
    message = outcome.isNotConfirmed
      ? `${outcome.message} ${NOT_CONFIRMED_HINT}`
      : outcome.message;
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    message = null;
    problems = [];
    if (card !== undefined) {
      const edit = changes();
      // Nothing changed: nothing is sent.
      if (Object.keys(edit).length === 0) return onclose();
      isSaving = true;
      const outcome = await onupdate(card.id, card.version, edit);
      isSaving = false;
      if (outcome.saved) return onclose();
      return showFailure(outcome);
    }
    if (isEditedSinceFailure()) requestKey = crypto.randomUUID();
    isSaving = true;
    const outcome = await oncreate(
      {
        title: values.title,
        note: values.note,
        status: values.status,
        projectId: orNull(values.project),
        assigneeId: orNull(values.assignee),
      },
      requestKey,
    );
    isSaving = false;
    if (outcome.saved) return onclose();
    showFailure(outcome);
  }

  const problemText = (item: FieldFailure): string =>
    `${FIELD_LABELS[item.field] ?? item.field} ${item.message}`;
</script>

<Dialog title={isEdit ? "Edit card" : "New card"} {onclose}>
  {@render announcer()}
  <form class="flex flex-col gap-4" onsubmit={submit} novalidate>
    {#if problems.length > 0}
      <div class="rounded-md border border-bad bg-bad-bg p-3 text-ui text-bad">
        <strong>The card was not saved.</strong>
        <ul class="mt-1 list-disc pl-5">
          {#each problems as item (item.field + item.rule)}
            <li id={`${uid}-error-${item.field}`}>{problemText(item)}</li>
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

    {#if noteFailure !== null}
      <FailureMessage lead="The note did not load." message={noteFailure} />
    {/if}

    <TextField
      label="Title"
      errorId={errorId("title")}
      bind:value={values.title}
    />
    {#if isNoteLoading}
      <p role="status" class="text-mut">Loading the note.</p>
    {:else}
      <TextField
        label="Note"
        isMultiline
        errorId={errorId("note")}
        bind:value={values.note}
      />
    {/if}
    <SelectField
      label="Column"
      options={statusOptions}
      bind:value={values.status}
    />
    <SelectField
      label="Project"
      options={projectOptions}
      errorId={errorId("project_id")}
      bind:value={values.project}
    />
    <SelectField
      label="Assignee"
      options={assigneeOptions}
      errorId={errorId("assignee_id")}
      bind:value={values.assignee}
    />

    <DialogFooter>
      <Button
        type="submit"
        disabled={isSaving || isNoteLoading || noteFailure !== null}
      >
        {isEdit ? "Save changes" : "Save card"}
      </Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </DialogFooter>
  </form>
</Dialog>
