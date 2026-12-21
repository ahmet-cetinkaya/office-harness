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
    type CardStatus,
  } from "../models/board";
  import type { CardDraft, CreateOutcome } from "../state/board-controller";

  interface Named {
    id: string;
    name: string;
  }

  interface Props {
    /** The column and project that the new card starts in. */
    initialStatus?: CardStatus;
    initialProjectId?: string | null;
    projects: Named[];
    agents: Named[];
    /** The board's live region, which this dialog holds while it is open. */
    announcer: Snippet;
    oncreate: (draft: CardDraft, requestKey: string) => Promise<CreateOutcome>;
    onclose: () => void;
  }

  let {
    initialStatus = "todo",
    initialProjectId = null,
    projects,
    agents,
    announcer,
    oncreate,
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

  // A link to a project that is no longer in the office shows as none.
  // svelte-ignore state_referenced_locally
  const opening = {
    title: "",
    note: "",
    status: initialStatus,
    project: projects.some((item) => item.id === initialProjectId)
      ? (initialProjectId ?? NONE)
      : NONE,
    assignee: NONE,
  };

  let values = $state({ ...opening });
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

  function showFailure(outcome: {
    problems: FieldFailure[];
    message: string;
    isNotConfirmed: boolean;
  }): void {
    failedWith = { ...values };
    problems = outcome.problems;
    message = outcome.isNotConfirmed
      ? `${outcome.message} ${ADD_NOT_CONFIRMED_HINT}`
      : outcome.message;
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    message = null;
    problems = [];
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

<Dialog title="New card" {onclose}>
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
      <Button type="submit" disabled={isSaving}>Save card</Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </DialogFooter>
  </form>
</Dialog>
