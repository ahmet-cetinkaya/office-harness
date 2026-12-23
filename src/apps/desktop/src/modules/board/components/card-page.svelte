<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import Button from "$shared/ui/button.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { FieldFailure } from "../../../core/api";
  import {
    withAttachment,
    withoutAttachment,
    type Attachment,
  } from "../models/attachment";
  import {
    changerText,
    COLUMNS,
    EDIT_NOT_CONFIRMED_HINT,
    timeLook,
    withActivityEntry,
    withComment,
    withoutComment,
    type ActivityEntry,
    type Card,
    type CardStatus,
    type CardDetails,
    type CardEdit,
    type Comment,
  } from "../models/board";
  import type { ActivityNames } from "../models/activity-text";
  import {
    cardEditOf,
    draftOf,
    NO_LINK,
    type PageDraft,
  } from "../models/page-draft";
  import { createLinkOpener } from "../services/link-opener";
  import type {
    BoardController,
    CommentEvent,
  } from "../state/board-controller";
  import ActivityList from "./activity-list.svelte";
  import AttachmentSection from "./attachment-section.svelte";
  import CardPropertySelect from "./card-property-select.svelte";
  import CommentSection from "./comment-section.svelte";
  import MarkdownEditor from "./markdown-editor.svelte";
  import MarkdownView from "./markdown-view.svelte";
  import UploadNotices from "./upload-notices.svelte";

  interface Named {
    id: string;
    name: string;
  }

  type PageStep = "up" | "down";

  interface Props {
    controller: BoardController;
    cardId: string;
    /** The card as the board shows it now, or null once it left the board. */
    card: Card | null;
    /** True when the page opens ready to edit, from the Edit action. */
    startsInEdit: boolean;
    projects: Named[];
    agents: Named[];
    /** The archived agents, which a card and its activity still name. */
    archivedAgents: Named[];
    /** The current names of the card's project and assignee, as text. */
    projectName: string | null;
    assigneeName: string | null;
    /** The board's live region, which the page holds while it is open. */
    announcer: Snippet;
    ondelete: () => void;
    /** Tells whether the column has a card that way. */
    canStep: (step: PageStep) => boolean;
    /** Shows the previous ("up") or the next ("down") card of the column. */
    onstep: (step: PageStep) => void;
    onclose: () => void;
  }

  let {
    controller,
    cardId,
    card,
    startsInEdit,
    projects,
    agents,
    archivedAgents,
    projectName,
    assigneeName,
    announcer,
    ondelete,
    canStep,
    onstep,
    onclose,
  }: Props = $props();

  type Reading =
    | { kind: "loading" }
    | { kind: "failed"; message: string }
    | { kind: "ready"; details: CardDetails };

  /** What an open edit holds: the text it started from, the typed text, and
   * the version it saw, so a save after another change is refused (0028/FR-001). */
  interface Edit {
    opening: PageDraft;
    draft: PageDraft;
    expectedVersion: number;
  }

  /** What the person was doing when the discard question came up. */
  type DiscardTarget = "close" | "cancel" | "edit" | "delete" | PageStep;

  /** One change to the comments, the attachments, or the activity that
   * arrived or was kept. */
  type PageChange =
    | { kind: "kept"; comment: Comment }
    | { kind: "removed"; commentId: string }
    | { kind: "attachment_kept"; attachment: Attachment }
    | { kind: "attachment_removed"; attachmentId: string }
    | { kind: "entry"; entry: ActivityEntry };

  // The links of the edit form name what the person types; the texts keep the
  // server's own field names for the rest.
  const FIELD_LABELS: Record<string, string> = {
    project_id: "project",
    assignee_id: "assignee",
    note: "description",
  };
  const NOT_KNOWN_TEXT = "Not known";
  const COPIED_TEXT = "The text is on the clipboard.";
  const NOT_COPIED_TEXT =
    "The clipboard could not be used. The system refused it or has none.";

  const uid = $props.id();
  const titleId = `${uid}-title`;
  const CLOSE_ICON_PATH = "M5 5l10 10M15 5L5 15";
  // Escape ends the page only from the page and from the board (0104/FR-006).
  const PAGE_REGIONS = "[data-region='card'], [data-region='middle']";
  const openLink = createLinkOpener();

  // svelte-ignore state_referenced_locally
  let lastCard = $state(card);
  $effect(() => {
    if (card !== null) lastCard = card;
  });
  const title = $derived(lastCard?.title ?? "");

  let reading = $state<Reading>({ kind: "loading" });
  let comments = $state<Comment[]>([]);
  let attachments = $state<Attachment[]>([]);
  let uploadingCount = $state(0);
  let uploadFailures = $state<string[]>([]);
  let activity = $state<ActivityEntry[]>([]);
  let isActivityTrimmed = $state(false);
  let latestRead = 0;
  // Invoke answers and events have no order between them, so each read keeps
  // the changes that arrive until its answer is applied.
  let changesDuringRead: PageChange[] = [];
  // The revision that the last read of the body was for, so a change that
  // another window or an agent keeps is read once and not again.
  // svelte-ignore state_referenced_locally
  let readRevision = card?.revision ?? 0;
  // svelte-ignore state_referenced_locally
  let isEditWanted = startsInEdit;

  let edit = $state<Edit | null>(null);
  let discardTarget = $state<DiscardTarget | null>(null);
  let problems = $state<FieldFailure[]>([]);
  let message = $state<string | null>(null);
  let isSaving = $state(false);
  let linkFailure = $state<string | null>(null);
  let copyStatus = $state<string | null>(null);
  let heading = $state<HTMLHeadingElement | null>(null);
  let editForm = $state<HTMLFormElement | null>(null);

  // The title takes focus without starting an edit (0104/FR-005).
  onMount(() => heading?.focus());
  let editButton = $state<HTMLButtonElement | null>(null);
  let keepButton = $state<HTMLButtonElement | null>(null);
  let copyButton = $state<HTMLButtonElement | null>(null);

  // The body is read when the page opens (0027 D6) and again when the card
  // changed elsewhere. A late answer of an earlier read is dropped.
  async function read(): Promise<void> {
    const round = ++latestRead;
    changesDuringRead = [];
    const outcome = await controller.loadDetails(cardId);
    if (round !== latestRead) return;
    if ("failure" in outcome) {
      if (reading.kind !== "ready") {
        reading = { kind: "failed", message: outcome.failure };
      }
      return;
    }
    readRevision = Math.max(readRevision, outcome.card.revision);
    reading = { kind: "ready", details: outcome.card };
    // The answer may be older than what arrived while it was on its way, so
    // those changes are applied to it in the order they came.
    const lists = changesDuringRead.reduce(applyChange, {
      comments: outcome.comments,
      attachments: outcome.attachments,
      activity: outcome.activity,
    });
    comments = lists.comments;
    attachments = lists.attachments;
    activity = lists.activity;
    isActivityTrimmed = outcome.isActivityTrimmed;
    if (isEditWanted) {
      isEditWanted = false;
      void beginEdit(outcome.card);
    }
  }

  function retry(): void {
    reading = { kind: "loading" };
    void read();
  }

  $effect(() => {
    void read();
  });

  // A comment that the person or an agent keeps shows within 2 seconds. An
  // activity entry arrives for a removed comment only; the entries of the
  // other changes come with the read that the card change starts below.
  interface Lists {
    comments: Comment[];
    attachments: Attachment[];
    activity: ActivityEntry[];
  }

  function applyChange(lists: Lists, change: PageChange): Lists {
    if (change.kind === "kept") {
      return {
        ...lists,
        comments: withComment(lists.comments, change.comment),
      };
    }
    if (change.kind === "removed") {
      return {
        ...lists,
        comments: withoutComment(lists.comments, change.commentId),
      };
    }
    if (change.kind === "attachment_kept") {
      return {
        ...lists,
        attachments: withAttachment(lists.attachments, change.attachment),
      };
    }
    if (change.kind === "attachment_removed") {
      return {
        ...lists,
        attachments: withoutAttachment(lists.attachments, change.attachmentId),
      };
    }
    return {
      ...lists,
      activity: withActivityEntry(lists.activity, change.entry),
    };
  }

  function show(change: PageChange): void {
    changesDuringRead.push(change);
    ({ comments, attachments, activity } = applyChange(
      { comments, attachments, activity },
      change,
    ));
  }

  function hearComments(event: CommentEvent): void {
    if (event.kind === "resync") return void read();
    if (event.cardId !== cardId) return;
    if (event.kind === "changed")
      show({ kind: "kept", comment: event.comment });
    else if (event.kind === "deleted") {
      show({ kind: "removed", commentId: event.commentId });
    } else if (event.kind === "attachment_changed") {
      show({ kind: "attachment_kept", attachment: event.attachment });
    } else if (event.kind === "attachment_removed") {
      show({ kind: "attachment_removed", attachmentId: event.attachmentId });
    } else show({ kind: "entry", entry: event.entry });
  }
  $effect(() => controller.subscribeCommentEvents(hearComments));

  const activityNames: ActivityNames = {
    project: (id) => projects.find((item) => item.id === id)?.name ?? null,
    assignee: (id) => {
      const active = agents.find((item) => item.id === id);
      if (active !== undefined) return active.name;
      const archived = archivedAgents.find((item) => item.id === id);
      return archived === undefined ? null : `${archived.name} (archived)`;
    },
  };
  $effect(() => {
    if (card === null || reading.kind !== "ready") return;
    if (card.revision <= readRevision) return;
    readRevision = card.revision;
    void read();
  });

  const statusOptions = COLUMNS.map((column) => ({
    value: column.status,
    label: column.label,
  }));
  const projectOptions = $derived([
    { value: NO_LINK, label: "No project" },
    ...projects.map((item) => ({ value: item.id, label: item.name })),
  ]);
  const assigneeOptions = $derived([
    { value: NO_LINK, label: "No assignee" },
    ...agents.map((item) => ({ value: item.id, label: item.name })),
  ]);
  type Option = { value: string; label: string };
  // A link to an archived agent, or to one that left the list, is still shown
  // by the name that the card has for it.
  const withCurrent = (
    options: Option[],
    id: string | null,
    name: string | null,
  ): Option[] =>
    id === null || name === null || options.some((item) => item.value === id)
      ? options
      : [...options, { value: id, label: name }];
  const linkValue = (id: string | null, name: string | null): string =>
    id === null || name === null ? NO_LINK : id;
  const linkOf = (value: string): string | null =>
    value === NO_LINK ? null : value;
  const errorId = (field: string): string | undefined =>
    problems.some((item) => item.field === field)
      ? `${uid}-error-${field}`
      : undefined;
  const problemText = (item: FieldFailure): string =>
    `${FIELD_LABELS[item.field] ?? item.field} ${item.message}`;

  // True only after the person changed the document of the editor, so a body
  // that was not touched is never sent and stays byte for byte (0090/FR-004).
  let isBodyChanged = $state(false);
  // The typed text of the comment boxes that hold any. They unmount with the
  // read view, so none is left once the edit form opens.
  let commentDrafts = $state<{ boxId: string; text: string }[]>([]);
  const hasCommentDraft = $derived(commentDrafts.length > 0);

  function changeCommentDraft(boxId: string, text: string | null): void {
    // A card that was deleted elsewhere takes the boxes with it; their text
    // stays here for "Copy text".
    if (card === null) return;
    const others = commentDrafts.filter((known) => known.boxId !== boxId);
    commentDrafts = text === null ? others : [...others, { boxId, text }];
  }

  /** The title while the person changes it in its place, and the version that
   * the change started from, so a change of another window is not lost. */
  interface TitleEdit {
    text: string;
    opening: string;
    expectedVersion: number;
  }
  let titleEdit = $state<TitleEdit | null>(null);
  let titleInput = $state<HTMLInputElement | null>(null);
  let titleEditButton = $state<HTMLButtonElement | null>(null);

  const hasUnsavedTitle = $derived(
    titleEdit !== null && titleEdit.text !== titleEdit.opening,
  );
  const hasUnsavedEdit = $derived(
    hasUnsavedTitle ||
      (edit !== null &&
        Object.keys(cardEditOf(edit.opening, edit.draft, isBodyChanged))
          .length > 0),
  );
  const isTextCopied = $derived(copyStatus === COPIED_TEXT);
  // The text of a deleted card is safe once the clipboard has it.
  const hasTextToLose = $derived(
    (hasUnsavedEdit || hasCommentDraft) && !(card === null && isTextCopied),
  );

  async function focusEditField(): Promise<void> {
    await tick();
    if (card === null) return copyButton?.focus();
    if (titleEdit !== null) return titleInput?.focus();
    // Focus stays in the page, so that Escape still reaches it (0104/FR-006).
    (editForm?.querySelector("input") ?? heading)?.focus();
  }

  // A card that was deleted elsewhere takes the control with focus with it
  // (0104/FR-012).
  $effect(() => {
    if (card !== null) return;
    void tick().then(() => {
      if (document.activeElement === document.body) heading?.focus();
    });
  });

  async function focusEditButton(): Promise<void> {
    await tick();
    editButton?.focus();
  }

  async function beginEdit(details: CardDetails): Promise<void> {
    const opening = draftOf(
      details,
      projects.map((item) => item.id),
      agents.map((item) => item.id),
    );
    edit = { opening, draft: { ...opening }, expectedVersion: details.version };
    titleEdit = null;
    isBodyChanged = false;
    problems = [];
    message = null;
    await focusEditField();
  }

  function endEdit(): void {
    edit = null;
    problems = [];
    message = null;
    void focusEditButton();
  }

  // A change of one field in its place is one change of the card, and never
  // sends another field (0090/FR-013).
  async function keepField(
    expectedVersion: number,
    change: CardEdit,
  ): Promise<boolean> {
    problems = [];
    message = null;
    const outcome = await controller.updateCard(
      cardId,
      expectedVersion,
      change,
    );
    if (outcome.saved) followOwnChange(outcome.card.version);
    else showFailure(outcome);
    return outcome.saved;
  }

  // A row that the person changes while the title is open must not make the
  // title a conflict. Only the version right after the one that the title saw
  // is followed, so a change of another window is still refused.
  function followOwnChange(version: number): void {
    if (titleEdit?.expectedVersion !== version - 1) return;
    titleEdit.expectedVersion = version;
  }

  async function beginTitleEdit(current: Card): Promise<void> {
    // The person chose the title over the edit form that waits for the read.
    isEditWanted = false;
    titleEdit = {
      text: current.title,
      opening: current.title,
      expectedVersion: current.version,
    };
    await tick();
    titleInput?.select();
  }

  async function endTitleEdit(): Promise<void> {
    titleEdit = null;
    problems = [];
    message = null;
    await tick();
    titleEditButton?.focus();
  }

  async function keepTitle(): Promise<void> {
    if (titleEdit === null || isSaving) return;
    if (!hasUnsavedTitle) return void endTitleEdit();
    isSaving = true;
    const isKept = await keepField(titleEdit.expectedVersion, {
      title: titleEdit.text,
    });
    isSaving = false;
    if (isKept) await endTitleEdit();
  }

  function handleTitleKeys(event: KeyboardEvent): void {
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void keepTitle();
    } else if (event.key === "Escape" && discardTarget === null) {
      // The page would close otherwise.
      event.preventDefault();
      event.stopPropagation();
      void endTitleEdit();
    }
  }

  function showFailure(outcome: {
    problems: FieldFailure[];
    message: string;
    isNotConfirmed: boolean;
  }): void {
    problems = outcome.problems;
    message = outcome.isNotConfirmed
      ? `${outcome.message} ${EDIT_NOT_CONFIRMED_HINT}`
      : outcome.message;
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (edit === null) return;
    problems = [];
    message = null;
    const patch = cardEditOf(edit.opening, edit.draft, isBodyChanged);
    // Nothing changed: nothing is sent.
    if (Object.keys(patch).length === 0) return endEdit();
    isSaving = true;
    const outcome = await controller.updateCard(
      cardId,
      edit.expectedVersion,
      patch,
    );
    isSaving = false;
    if (outcome.saved) return endEdit();
    showFailure(outcome);
  }

  async function askToDiscard(target: DiscardTarget): Promise<void> {
    discardTarget = target;
    await tick();
    keepButton?.focus();
  }

  function keepEditing(): void {
    discardTarget = null;
    void focusEditField();
  }

  function discard(): void {
    const target = discardTarget;
    discardTarget = null;
    // Every other way on needs a card.
    if (target === "close" || card === null) return onclose();
    if (target === "delete") return ondelete();
    if (target === "up" || target === "down") return onstep(target);
    if (target === "edit") {
      if (reading.kind === "ready") void beginEdit(reading.details);
      return;
    }
    endEdit();
  }

  // Escape and Close ask first when a typed change would be lost; Escape on
  // the question keeps the edit.
  function requestClose(): void {
    if (discardTarget !== null) return keepEditing();
    if (hasTextToLose) return void askToDiscard("close");
    onclose();
  }

  // The confirmation takes the place of the page.
  function requestDelete(): void {
    if (hasTextToLose) return void askToDiscard("delete");
    ondelete();
  }

  // A dialog, a list, or an editor that used the key keeps it for itself.
  function closeOnEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    const origin = event.target as Element | null;
    if (origin?.closest("dialog") != null) return;
    if (origin?.closest(PAGE_REGIONS) == null) return;
    event.preventDefault();
    requestClose();
  }

  const STEP_KEYS: Record<string, PageStep> = {
    PageUp: "up",
    PageDown: "down",
  };

  function stepOnKey(event: KeyboardEvent): void {
    const step = STEP_KEYS[event.key];
    const isPlainAlt =
      event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey;
    if (step === undefined || !isPlainAlt) return;
    event.preventDefault();
    if (discardTarget !== null || !canStep(step)) return;
    if (hasTextToLose) return void askToDiscard(step);
    onstep(step);
  }

  function handleWindowKeys(event: KeyboardEvent): void {
    closeOnEscape(event);
    stepOnKey(event);
  }

  function requestCancel(): void {
    if (hasUnsavedEdit) return void askToDiscard("cancel");
    endEdit();
  }

  // Opening the edit form drops the comment boxes, so a typed comment asks
  // the same question as a close.
  function requestEdit(details: CardDetails): void {
    if (hasCommentDraft || hasUnsavedTitle) return void askToDiscard("edit");
    void beginEdit(details);
  }

  function textToCopy(): string {
    const details = reading.kind === "ready" ? reading.details : null;
    const shown = edit?.draft ?? {
      title: titleEdit?.text ?? title,
      note: details?.note ?? "",
    };
    return [shown.title, shown.note, ...commentDrafts.map(({ text }) => text)]
      .filter((text) => text !== "")
      .join("\n\n");
  }

  async function copyText(): Promise<void> {
    try {
      await writeText(textToCopy());
      copyStatus = COPIED_TEXT;
    } catch {
      copyStatus = NOT_COPIED_TEXT;
    }
  }

  function changeBody(markdown: string | null): void {
    if (edit === null) return;
    isBodyChanged = markdown !== null;
    edit.draft.note = markdown ?? edit.opening.note;
  }

  // The files of a pick, a drop, or a paste go up one after another; each one
  // that is kept shows at once, and each refusal names its file and its rule.
  async function addFiles(files: File[]): Promise<void> {
    if (files.length === 0) return;
    uploadFailures = [];
    uploadingCount += files.length;
    const outcomes = await controller.addAttachments(cardId, files);
    uploadingCount -= files.length;
    for (const outcome of outcomes) {
      if (outcome.saved) {
        show({ kind: "attachment_kept", attachment: outcome.attachment });
      } else uploadFailures = [...uploadFailures, outcome.message];
    }
  }

  const isFileDrag = (event: DragEvent): boolean =>
    event.dataTransfer?.types.includes("Files") === true;

  // The window must not open a dropped file, so a file drag is always taken.
  // A drop that an editor already took is not taken again.
  function allowFileDrop(event: DragEvent): void {
    if (card !== null && isFileDrag(event)) event.preventDefault();
  }

  function dropFiles(event: DragEvent): void {
    if (card === null || event.defaultPrevented || !isFileDrag(event)) return;
    event.preventDefault();
    void addFiles([...(event.dataTransfer?.files ?? [])]);
  }

  async function openBodyLink(address: string): Promise<void> {
    const result = await openLink(address);
    linkFailure = result.opened ? null : result.message;
  }
</script>

{#snippet timeRows(current: Card)}
  {@const changed = timeLook(current.changedAt, Date.now())}
  {@const created = timeLook(current.createdAt, Date.now())}
  <dt class="text-mut">Last changed</dt>
  <dd class="text-fg">
    {changerText(current.changer)}{#if changed !== null}, <time
        datetime={changed.iso}
        title={changed.full}>{changed.relative}</time
      >{/if}
  </dd>
  <dt class="text-mut">Created</dt>
  <dd class="text-fg">
    {#if created === null}
      {NOT_KNOWN_TEXT}
    {:else}
      <time datetime={created.iso} title={created.full}>{created.relative}</time
      >
    {/if}
  </dd>
{/snippet}

{#snippet failures()}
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
{/snippet}

{#snippet readView(current: Card)}
  {@render failures()}
  <dl
    class="grid items-center grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-ui"
  >
    <dt class="text-mut">Status</dt>
    <dd class="text-fg">
      <CardPropertySelect
        label="Status"
        value={current.status}
        options={statusOptions}
        onchoose={(status) =>
          keepField(current.version, { status: status as CardStatus })}
      />
    </dd>
    <dt class="text-mut">Assignee</dt>
    <dd class="text-fg">
      <CardPropertySelect
        label="Assignee"
        value={linkValue(current.assigneeId, assigneeName)}
        options={withCurrent(assigneeOptions, current.assigneeId, assigneeName)}
        onchoose={(id) =>
          keepField(current.version, { assigneeId: linkOf(id) })}
      />
    </dd>
    <dt class="text-mut">Project</dt>
    <dd class="text-fg">
      <CardPropertySelect
        label="Project"
        value={linkValue(current.projectId, projectName)}
        options={withCurrent(projectOptions, current.projectId, projectName)}
        onchoose={(id) => keepField(current.version, { projectId: linkOf(id) })}
      />
    </dd>
    {@render timeRows(current)}
  </dl>
  {#if reading.kind === "loading"}
    <p role="status" class="text-ui text-mut">Loading the task</p>
  {:else if reading.kind === "failed"}
    <FailureMessage
      lead="The task could not be read."
      message={reading.message}
    />
    <div><Button variant="secondary" onclick={retry}>Retry</Button></div>
  {:else}
    {@const details = reading.details}
    {#if details.note === ""}
      <p class="text-ui text-mut">
        No description.
        <button
          type="button"
          class="text-acc underline"
          onclick={() => requestEdit(details)}>Add one</button
        >
      </p>
    {:else}
      <div data-part="body">
        <MarkdownView body={details.note} onOpenLink={openBodyLink} />
      </div>
    {/if}
    {#if linkFailure !== null}
      <FailureMessage lead="The link did not open." message={linkFailure} />
    {/if}
    <AttachmentSection
      {controller}
      {attachments}
      {uploadingCount}
      failures={uploadFailures}
      onAdd={(files) => void addFiles(files)}
      onRemoved={(attachmentId) =>
        show({ kind: "attachment_removed", attachmentId })}
    />
    <CommentSection
      {controller}
      {cardId}
      {comments}
      onKept={(comment) => show({ kind: "kept", comment })}
      onRemoved={(commentId) => show({ kind: "removed", commentId })}
      onOpenLink={openBodyLink}
      onFiles={(files) => void addFiles(files)}
      onDraftChange={changeCommentDraft}
      mentionAgents={agents}
      agentNameOf={activityNames.assignee}
    />
    <ActivityList
      entries={activity}
      isTrimmed={isActivityTrimmed}
      names={activityNames}
    />
  {/if}
  <DialogFooter>
    {#if discardTarget === null}
      <Button
        bind:element={editButton}
        disabled={reading.kind !== "ready"}
        onclick={() => reading.kind === "ready" && requestEdit(reading.details)}
      >
        Edit
      </Button>
      <Button variant="danger" onclick={requestDelete}>Delete</Button>
      <Button variant="secondary" onclick={requestClose}>Close</Button>
    {:else}
      {@render discardQuestion()}
    {/if}
  </DialogFooter>
{/snippet}

{#snippet discardQuestion()}
  <p role="alert" class="w-full text-ui font-semibold text-fg">
    Discard your changes?
  </p>
  <Button variant="danger" onclick={discard}>Discard</Button>
  <Button bind:element={keepButton} variant="secondary" onclick={keepEditing}>
    {card === null ? "Keep the text" : "Keep editing"}
  </Button>
{/snippet}

{#snippet editView(current: Card, open: Edit)}
  {@const draft = open.draft}
  <form
    bind:this={editForm}
    class="flex flex-col gap-4"
    onsubmit={save}
    novalidate
  >
    {@render failures()}
    <TextField
      label="Title"
      errorId={errorId("title")}
      bind:value={draft.title}
    />
    <SelectField
      label="Status"
      options={statusOptions}
      bind:value={draft.status}
    />
    <SelectField
      label="Assignee"
      options={assigneeOptions}
      errorId={errorId("assignee_id")}
      bind:value={draft.assignee}
    />
    <SelectField
      label="Project"
      options={projectOptions}
      errorId={errorId("project_id")}
      bind:value={draft.project}
    />
    <div class="flex flex-col gap-1">
      <span id={`${uid}-note-label`} class="text-ui font-semibold text-fg"
        >Description</span
      >
      <MarkdownEditor
        markdown={open.opening.note}
        labelId={`${uid}-note-label`}
        errorId={errorId("note")}
        onChange={changeBody}
        onFiles={(files) => void addFiles(files)}
        onOpenLink={openBodyLink}
      />
    </div>
    <UploadNotices {uploadingCount} failures={uploadFailures} />
    {#if linkFailure !== null}
      <FailureMessage lead="The link did not open." message={linkFailure} />
    {/if}
    <dl class="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-ui">
      {@render timeRows(current)}
    </dl>
    <DialogFooter>
      {#if discardTarget === null}
        <Button type="submit" disabled={isSaving}>Save</Button>
        <Button variant="secondary" onclick={requestCancel}>Cancel</Button>
      {:else}
        {@render discardQuestion()}
      {/if}
    </DialogFooter>
  </form>
{/snippet}

<svelte:window
  onkeydown={handleWindowKeys}
  ondragover={allowFileDrop}
  ondrop={dropFiles}
/>

{#snippet titleAction()}
  {#if card !== null}
    {@const current = card}
    <Button
      bind:element={titleEditButton}
      variant="secondary"
      size="compact"
      onclick={() => void beginTitleEdit(current)}>Change title</Button
    >
  {/if}
{/snippet}

{#snippet titleField()}
  {#if titleEdit !== null}
    <input
      bind:this={titleInput}
      bind:value={titleEdit.text}
      aria-label="Title"
      aria-describedby={errorId("title")}
      aria-invalid={errorId("title") === undefined ? undefined : "true"}
      readonly={isSaving}
      onkeydown={handleTitleKeys}
      class={FIELD_CLASS}
    />
  {/if}
{/snippet}

<section aria-labelledby={titleId} class="flex min-h-0 flex-1 flex-col">
  <div class="flex shrink-0 items-start gap-3 px-[18px] pt-[18px] pb-3">
    <!-- The title takes focus only by script and takes no input, so it has no
    focus mark, which would look like a field; each control keeps its mark. -->
    <h2
      bind:this={heading}
      id={titleId}
      tabindex="-1"
      class={titleEdit === null || card === null
        ? "flex-1 text-[17px] font-[650] outline-none! [overflow-wrap:anywhere]"
        : "sr-only"}
    >
      {title}
    </h2>
    {#if titleEdit !== null && card !== null}
      <div class="flex-1">{@render titleField()}</div>
    {:else if edit === null}
      {@render titleAction()}
    {/if}
    <button
      type="button"
      class="-mt-0.5 -mr-1 grid size-7 shrink-0 place-items-center rounded-md text-mut hover:bg-s2 hover:text-fg"
      onclick={requestClose}
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 20 20"
        class="h-4 w-4 fill-none stroke-current stroke-[1.8]"
        stroke-linecap="round"
      >
        <path d={CLOSE_ICON_PATH} />
      </svg>
      <span class="sr-only">Close</span>
    </button>
  </div>
  <div
    data-dialog-body
    class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-[18px] pb-[18px] has-data-dialog-footer:pb-0"
  >
    {@render announcer()}
    {#if card === null}
      <p role="status" class="text-ui text-fg">This task was deleted.</p>
      {#if copyStatus !== null}
        <p role="status" class="text-ui text-mut">{copyStatus}</p>
      {/if}
      <DialogFooter>
        {#if discardTarget === null}
          <Button bind:element={copyButton} onclick={() => void copyText()}
            >Copy text</Button
          >
          <Button variant="secondary" onclick={requestClose}>Close</Button>
        {:else}
          {@render discardQuestion()}
        {/if}
      </DialogFooter>
    {:else if edit !== null}
      {@render editView(card, edit)}
    {:else}
      {@render readView(card)}
    {/if}
  </div>
</section>
