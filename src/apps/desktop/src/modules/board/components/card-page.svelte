<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import {
    isWithoutItsFiles,
    DROP_NOT_READ,
    needsTakingOnLinux,
    NO_FILES_HANDED,
    showsAddressList,
  } from "$shared/file-transfer";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { FieldFailure } from "../../../core/api";
  import { dataFolderPlatform } from "../../../core/connection/data-folder-place";
  import {
    withAttachment,
    withoutAttachment,
    type Attachment,
  } from "../models/attachment";
  import {
    EDIT_NOT_CONFIRMED_HINT,
    withActivityEntry,
    withComment,
    withoutComment,
    type ActivityEntry,
    type Card,
    type CardDetails,
    type CardEdit,
    type Comment,
  } from "../models/board";
  import type { ActivityNames } from "../models/activity-text";
  import { CARD_DRAG_TYPE } from "../models/card-focus";
  import {
    droppedFileSources,
    type FileSource,
  } from "../services/dropped-files";
  import { createLinkOpener } from "../services/link-opener";
  import type {
    BoardController,
    CommentEvent,
  } from "../state/board-controller";
  import type {
    CardPageSnapshot,
    CardPageStore,
    UnsavedPart,
  } from "../state/card-page-state";
  import ActivityList from "./activity-list.svelte";
  import AttachmentSection from "./attachment-section.svelte";
  import CardDescription from "./card-description.svelte";
  import CardProperties from "./card-properties.svelte";
  import CardTitle from "./card-title.svelte";
  import CardTopBar from "./card-top-bar.svelte";
  import CommentSection from "./comment-section.svelte";

  interface Named {
    id: string;
    name: string;
  }

  type PageStep = "up" | "down";

  interface Props {
    controller: BoardController;
    /** Holds the open card and every typed text. */
    store: CardPageStore;
    cardId: string;
    /** The card as the board shows it now, or null once it left the board. */
    card: Card | null;
    /** "n of m in" and the column of the card. */
    place: string;
    projects: Named[];
    agents: Named[];
    /** The archived agents, which a card and its activity still name. */
    archivedAgents: Named[];
    /** The current names of the card's project and assignee, as text. */
    projectName: string | null;
    assigneeName: string | null;
    ondelete: () => void;
    /** Tells whether the column has a card that way. */
    canStep: (step: PageStep) => boolean;
    /** Shows the previous ("up") or the next ("down") card of the column. */
    onstep: (step: PageStep) => void;
    onclose: () => void;
  }

  let {
    controller,
    store,
    cardId,
    card,
    place,
    projects,
    agents,
    archivedAgents,
    projectName,
    assigneeName,
    ondelete,
    canStep,
    onstep,
    onclose,
  }: Props = $props();

  type Reading =
    | { kind: "loading" }
    | { kind: "failed"; message: string }
    | { kind: "ready"; details: CardDetails };

  /** One change to the comments, the attachments, or the activity that
   * arrived or was kept. */
  type PageChange =
    | { kind: "kept"; comment: Comment }
    | { kind: "removed"; commentId: string }
    | { kind: "attachment_kept"; attachment: Attachment }
    | { kind: "attachment_removed"; attachmentId: string }
    | { kind: "entry"; entry: ActivityEntry };

  // The words that the person knows for the server's field names.
  const FIELD_LABELS: Record<string, string> = {
    project_id: "project",
    assignee_id: "assignee",
    note: "description",
  };
  const COPIED_TEXT = "The text is on the clipboard.";
  const NOT_COPIED_TEXT =
    "The clipboard could not be used. The system refused it or has none.";
  // Escape ends the page only from the page and from the board (0104/FR-006).
  const PAGE_REGIONS = "[data-region='card'], [data-region='middle']";
  const TEXT_FIELDS = "input, textarea, [contenteditable='true']";

  const uid = $props.id();
  const headingId = `${uid}-title`;
  const openLink = createLinkOpener();

  // svelte-ignore state_referenced_locally
  let page = $state.raw<CardPageSnapshot>(store.snapshot);
  $effect(() => store.subscribe((next) => (page = next)));

  // svelte-ignore state_referenced_locally
  let lastCard = $state(card);
  $effect(() => {
    if (card !== null) lastCard = card;
  });
  const title = $derived(lastCard?.title ?? page.open?.title ?? "");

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
  let isEditWanted = false;

  let problems = $state<FieldFailure[]>([]);
  let message = $state<string | null>(null);
  let linkFailure = $state<string | null>(null);
  let copyStatus = $state<string | null>(null);
  let deletedBy = $state<string | null>(null);
  let titlePart = $state<CardTitle | null>(null);
  let descriptionPart = $state<CardDescription | null>(null);
  let pageElement = $state<HTMLElement | null>(null);

  export function focusTitle(): void {
    titlePart?.focus();
  }

  /** The Edit action: focus in the description, once the card is read. */
  export function startEdit(): void {
    if (descriptionPart === null) isEditWanted = true;
    else descriptionPart.start();
  }

  // The title takes focus without starting an edit (0104/FR-005).
  onMount(() => {
    if (!store.takeFocusWish()) return;
    focusTitle();
    isEditWanted = page.open?.startsInEdit === true;
  });

  // The person who moved the focus before the read keeps it.
  async function startWantedEdit(): Promise<void> {
    if (!isEditWanted) return;
    isEditWanted = false;
    await tick();
    const focused = document.activeElement;
    if (document.getElementById(headingId)?.contains(focused) !== true) return;
    descriptionPart?.start();
  }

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
    void startWantedEdit();
  }

  function retry(): void {
    reading = { kind: "loading" };
    void read();
  }

  $effect(() => {
    untrack(() => void read());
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

  // The description as the office keeps it: a save of this page counts until
  // the card is read again.
  const kept = $derived.by(() => {
    if (reading.kind !== "ready") return null;
    const { note, version } = reading.details;
    const saved = page.keptDescription;
    return saved !== null && saved.version > version
      ? saved
      : { note, version };
  });
  const unsavedTexts = $derived(
    [page.title, page.description, ...page.comments]
      .map((draft) => draft?.text ?? "")
      .filter((text) => text !== ""),
  );

  $effect(() =>
    controller.subscribeRemovals((removal) => {
      if (removal.cardId !== cardId || removal.changer.kind !== "agent") return;
      deletedBy = removal.changer.name;
    }),
  );

  // A card that was deleted elsewhere takes the control with focus with it
  // (0104/FR-012).
  $effect(() => {
    if (card !== null) return;
    void tick().then(() => {
      if (document.activeElement === document.body) focusTitle();
    });
  });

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
    if (outcome.saved) return true;
    problems = outcome.problems;
    message = outcome.isNotConfirmed
      ? `${outcome.message} ${EDIT_NOT_CONFIRMED_HINT}`
      : outcome.message;
    return false;
  }

  const errorId = (field: string): string | undefined =>
    problems.some((item) => item.field === field)
      ? `${uid}-error-${field}`
      : undefined;

  async function copy(text: string): Promise<void> {
    try {
      await writeText(text);
      copyStatus = COPIED_TEXT;
    } catch {
      copyStatus = NOT_COPIED_TEXT;
    }
  }

  async function copyUnsaved(): Promise<void> {
    await copy(unsavedTexts.join("\n\n"));
    if (copyStatus === COPIED_TEXT) store.textCopied();
  }

  // The editor of a comment box is built after the page is drawn.
  function focusCommentBox(boxId: string): void {
    const selector = `[data-box-id="${CSS.escape(boxId)}"] [contenteditable]`;
    const focus = (): boolean => {
      const editor = pageElement?.querySelector<HTMLElement>(selector);
      editor?.focus();
      return editor != null;
    };
    if (pageElement === null || focus()) return;
    const built = new MutationObserver(() => {
      if (focus()) built.disconnect();
    });
    built.observe(pageElement, { childList: true, subtree: true });
  }

  // "Keep writing" goes back to the text that was asked about.
  function focusPart(part: UnsavedPart): void {
    if (part === "title") return void titlePart?.edit();
    if (part === "description") return descriptionPart?.start();
    focusCommentBox(store.snapshot.comments[0]?.boxId ?? "");
  }

  // A page that was drawn again has its texts once the card is read.
  $effect(() => {
    if (page.question !== null || reading.kind !== "ready") return;
    const part = store.takeFocusRequest();
    // After the question gave the focus back to the control that had it.
    if (part !== null) setTimeout(() => focusPart(part), 0);
  });

  // The editor takes Escape also when it has nothing to do with it, so an open
  // list is noted before the key reaches the editor.
  let hadOpenList = false;
  function noteOpenList(): void {
    const lists = pageElement?.querySelectorAll("[role='listbox']") ?? [];
    hadOpenList = [...lists].some((list) => list.checkVisibility());
  }

  // A dialog, a list, or a field that used the key keeps it for itself.
  function closeOnEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape") return;
    const origin = event.target as Element | null;
    const isEditorKey =
      !hadOpenList && origin?.closest("[contenteditable='true']") != null;
    if (event.defaultPrevented && !isEditorKey) return;
    if (origin?.closest("dialog") != null) return;
    if (origin?.closest(PAGE_REGIONS) == null) return;
    event.preventDefault();
    onclose();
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
    // From the card page only (0090/FR-016).
    const origin = event.target as Element | null;
    if (origin?.closest("[data-region='card']") == null) return;
    if (isInTextField(origin)) return;
    event.preventDefault();
    if (page.question === null && canStep(step)) onstep(step);
  }

  const isInTextField = (target: EventTarget | null): boolean =>
    target instanceof Element && target.closest(TEXT_FIELDS) !== null;

  function handleWindowKeys(event: KeyboardEvent): void {
    closeOnEscape(event);
    stepOnKey(event);
  }

  // The files of a pick, a drop, or a paste go up one after another; each one
  // that is kept shows at once, and each refusal names its file and its rule.
  async function addFiles(files: File[]): Promise<void> {
    if (files.length === 0) return;
    uploadFailures = [];
    uploadingCount += files.length;
    await attach(cardId, files);
    uploadingCount -= files.length;
  }

  async function attach(targetId: string, files: File[]): Promise<void> {
    const outcomes = await controller.addAttachments(targetId, files);
    for (const outcome of outcomes) {
      if (outcome.saved) {
        show({ kind: "attachment_kept", attachment: outcome.attachment });
      } else showUploadFailure(outcome.message);
    }
  }

  // Files still go up after the person left the page, which then cannot say
  // why one was refused; the board can.
  let isLeft = false;
  onDestroy(() => (isLeft = true));

  function showUploadFailure(text: string): void {
    if (isLeft) controller.showNotice(text);
    else uploadFailures = [...uploadFailures, text];
  }

  // The web view of Linux gives the page no dropped file, but the core has it.
  // The files stay with the card of the drop, whatever card shows later.
  async function addWithheldFiles(): Promise<void> {
    const targetId = cardId;
    const sources = await droppedFileSources();
    uploadFailures = sources.length === 0 ? [DROP_NOT_READ] : [];
    uploadingCount += sources.length;
    for (const source of sources) {
      await attachSource(targetId, source);
      uploadingCount -= 1;
    }
  }

  async function attachSource(
    targetId: string,
    source: FileSource,
  ): Promise<void> {
    let file: File;
    try {
      file = await source();
    } catch (failure) {
      showUploadFailure((failure as Error).message);
      return;
    }
    await attach(targetId, [file]);
  }

  // An editor takes a paste of files also when the system withholds them, and
  // then hands over none.
  function addEditorFiles(files: File[]): void {
    if (files.length === 0) uploadFailures = [NO_FILES_HANDED];
    else void addFiles(files);
  }

  // Taken before a text field sees it, which would write the path of the file.
  function takeWithheldDrop(event: DragEvent): void {
    refuseCard(event);
    if (card === null || !isWithoutItsFiles(event.dataTransfer)) return;
    event.preventDefault();
    event.stopPropagation();
    void addWithheldFiles();
  }

  // Taken before the editor sees it, which would write the card's id as text.
  function refuseCard(event: DragEvent): void {
    if (event.dataTransfer?.types.includes(CARD_DRAG_TYPE) !== true) return;
    event.preventDefault();
    event.stopPropagation();
    event.dataTransfer.dropEffect = "none";
  }

  const isFileDrag = (event: DragEvent): boolean =>
    event.dataTransfer?.types.includes("Files") === true;

  // Until the drop, a drag of files on Linux looks like the drag of a link.
  const mayHoldFiles = (event: DragEvent): boolean =>
    isFileDrag(event) ||
    (dataFolderPlatform() === "linux" && showsAddressList(event.dataTransfer));

  // The window must not open a dropped file, so a file drag is always taken.
  // A drop that an editor already took is not taken again.
  function allowFileDrop(event: DragEvent): void {
    if (card === null) return;
    const isTaken =
      isFileDrag(event) ||
      (dataFolderPlatform() === "linux" && needsTakingOnLinux(event));
    if (isTaken) event.preventDefault();
  }

  function dropFiles(event: DragEvent): void {
    if (card === null || event.defaultPrevented || !mayHoldFiles(event)) return;
    if (!isFileDrag(event) && isInTextField(event.target)) return;
    event.preventDefault();
    void addFiles([...(event.dataTransfer?.files ?? [])]);
  }

  async function openBodyLink(address: string): Promise<void> {
    const result = await openLink(address);
    linkFailure = result.opened ? null : result.message;
  }
</script>

<svelte:window onkeydowncapture={noteOpenList} onkeydown={handleWindowKeys} />

<!-- Files dropped here become attachments, and a dropped card changes
  nothing (0104/FR-013). -->
<section
  bind:this={pageElement}
  aria-labelledby={headingId}
  ondragenter={allowFileDrop}
  ondragover={allowFileDrop}
  ondrop={dropFiles}
  ondragentercapture={refuseCard}
  ondragovercapture={refuseCard}
  ondropcapture={takeWithheldDrop}
  class="flex min-h-0 flex-1 flex-col"
>
  <CardTopBar
    place={card === null ? "" : place}
    saveState={page.saveState}
    canStepUp={card !== null && canStep("up")}
    canStepDown={card !== null && canStep("down")}
    {onstep}
    ondelete={card === null ? null : ondelete}
    {onclose}
  />
  <!-- The top padding keeps the focus ring of the title inside the box that
  clips it. -->
  <div
    data-part="page-scroll"
    class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-6 pt-1 pb-12 max-[500px]:px-4"
  >
    <CardTitle
      bind:this={titlePart}
      {store}
      {headingId}
      {card}
      {title}
      draft={page.title}
      isSaving={page.isSavingTitle}
    />
    {#if copyStatus !== null}
      <p role="status" class="text-ui text-mut">{copyStatus}</p>
    {/if}
    {#if card === null}
      <p role="status" class="text-ui text-fg">
        This task was deleted.{deletedBy === null
          ? ""
          : ` ${deletedBy} deleted it.`}
      </p>
      {#if unsavedTexts.length > 0}
        <div>
          <Button onclick={() => void copyUnsaved()}>Copy text</Button>
        </div>
      {/if}
    {:else}
      {#if problems.length > 0}
        <div
          class="rounded-md border border-bad bg-bad-bg p-3 text-ui text-bad"
        >
          <strong>The card was not saved.</strong>
          <ul class="mt-1 list-disc pl-5">
            {#each problems as item (item.field + item.rule)}
              <li id={`${uid}-error-${item.field}`}>
                {FIELD_LABELS[item.field] ?? item.field}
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
      <CardProperties
        {card}
        {projects}
        {agents}
        {projectName}
        {assigneeName}
        onchange={keepField}
        {errorId}
      />
      {#if reading.kind === "loading"}
        <p role="status" class="text-ui text-mut">Loading the task</p>
      {:else if reading.kind === "failed"}
        <FailureMessage
          lead="The task could not be read."
          message={reading.message}
        />
        <div><Button variant="secondary" onclick={retry}>Retry</Button></div>
      {:else if kept !== null}
        <CommentSection
          {controller}
          {cardId}
          {comments}
          drafts={page.comments}
          onKept={(comment) => show({ kind: "kept", comment })}
          onRemoved={(commentId) => show({ kind: "removed", commentId })}
          onOpenLink={openBodyLink}
          onFiles={addEditorFiles}
          onDraftChange={store.typeComment}
          sendDraft={store.sendComment}
          mentionAgents={agents}
          agentNameOf={activityNames.assignee}
        />
        <CardDescription
          bind:this={descriptionPart}
          {store}
          note={kept.note}
          version={kept.version}
          isNewestRead={kept.version >= card.version}
          draft={page.description}
          onFiles={addEditorFiles}
          onOpenLink={openBodyLink}
          oncopy={(text) => void copy(text)}
        />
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
        <ActivityList
          entries={activity}
          isTrimmed={isActivityTrimmed}
          names={activityNames}
        />
      {/if}
    {/if}
  </div>
</section>
