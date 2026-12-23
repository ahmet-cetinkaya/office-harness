<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { EditorAction } from "../models/editor-action";
  import { PICTURE_REFUSAL } from "../models/markdown-paste";
  import { matchingAgents, type MentionAgent } from "../models/mention";
  import type { MentionKey } from "../services/editor-mentions";
  import type {
    FieldState,
    MarkdownEditor,
    MarkdownEditorOptions,
  } from "../services/markdown-editor";
  import { watchFocusLeaving } from "$shared/ui/focus-watch";
  import EditorToolbar from "./editor-toolbar.svelte";
  import LinkAddressField from "./link-address-field.svelte";
  import MentionList from "./mention-list.svelte";

  interface Props {
    /** The markdown that the editor opens with; later changes do not reload it. */
    markdown: string;
    /** The id of the label that names the field. */
    labelId: string;
    /** The id of the message that refuses the text, when one does. */
    errorId?: string;
    /** What the empty editor says. */
    placeholder?: string;
    /** The editor of a comment: no table button and no block menu; a table
     * that is typed or pasted still works. */
    isCompact?: boolean;
    /** True moves the caret into the editor when it has loaded. */
    isFocusedOnOpen?: boolean;
    /** True makes the text read-only, as while a comment is sent. */
    isReadOnly?: boolean;
    /** What the page says when a picture is pasted or dropped. */
    pictureRefusal?: string;
    /** Called with the files of a paste or a drop, which the page sends to the
     * attachment flow. Without it the editor shows `pictureRefusal`. */
    onFiles?: (files: File[]) => void;
    /** The new markdown after a change of the person, or null when the body is
     * back to what it was at the opening. */
    onChange: (markdown: string | null) => void;
    /** Called with an allowed address that the person activated. */
    onOpenLink: (address: string) => void;
    /** The agents that `@` offers; without them `@` is plain text. */
    mentionAgents?: MentionAgent[];
    /** The agents that the text already mentions, a deleted one included. */
    mentionIds?: string[];
  }

  let {
    markdown,
    labelId,
    errorId,
    placeholder,
    isCompact = false,
    isFocusedOnOpen = false,
    isReadOnly = false,
    pictureRefusal = PICTURE_REFUSAL,
    onFiles,
    onChange,
    onOpenLink,
    mentionAgents,
    mentionIds = [],
  }: Props = $props();

  const EDITOR_FAILURE =
    "The editor could not be loaded. Close the page and open it again.";

  const uid = $props.id();
  const mentionListId = `${uid}-agents`;
  const optionId = (index: number): string => `${mentionListId}-${index}`;

  let notice = $state<string | null>(null);
  let editor = $state.raw<MarkdownEditor | null>(null);
  let activeActions = $state<EditorAction[]>([]);
  let isAskingLink = $state(false);
  let activeBlock = $state<string | null>(null);
  let query = $state<string | null>(null);
  let activeAgentIndex = $state(0);

  const offeredAgents = $derived(
    query === null ? [] : matchingAgents(mentionAgents ?? [], query),
  );
  const activeAgent = $derived(offeredAgents[activeAgentIndex]);
  // The caret stays in the text while a list is open, so the active choice is
  // spoken from here.
  const announcement = $derived(activeBlock ?? activeAgent?.name ?? "");
  const fieldState = $derived<FieldState>({
    errorId,
    ...(activeAgent === undefined
      ? {}
      : {
          listId: mentionListId,
          activeOptionId: optionId(activeAgentIndex),
        }),
  });

  // The editor reports after each of its updates, so only new letters start
  // the list from its top.
  function followQuery(next: string | null): void {
    if (next === query) return;
    query = next;
    activeAgentIndex = 0;
  }

  function takeMentionKey(key: MentionKey): boolean {
    if (activeAgent === undefined) return false;
    const last = offeredAgents.length - 1;
    if (key === "ArrowDown") {
      activeAgentIndex = activeAgentIndex === last ? 0 : activeAgentIndex + 1;
    } else if (key === "ArrowUp") {
      activeAgentIndex = activeAgentIndex === 0 ? last : activeAgentIndex - 1;
    } else if (key !== "Escape") mention(activeAgent);
    return true;
  }

  function mention(agent: MentionAgent): void {
    editor?.insertMention({ id: agent.id, name: agent.name });
  }

  function run(action: EditorAction): void {
    if (action !== "link") return editor?.runAction(action);
    if (activeActions.includes("link")) return editor?.removeLink();
    isAskingLink = true;
  }

  function addLink(address: string): void {
    isAskingLink = false;
    editor?.addLink(address);
  }

  function cancelLink(): void {
    isAskingLink = false;
    editor?.focus();
  }

  // The editor is its own chunk: it loads when a page starts to edit. The
  // parameter holds what changes while the editor lives.
  interface Live {
    fieldState: FieldState;
    isReadOnly: boolean;
  }

  function mountEditor(root: HTMLElement, initial: Live) {
    let current = initial;
    let isDestroyed = false;
    const endFocusWatch = watchFocusLeaving(() => root);
    const options: MarkdownEditorOptions = {
      root,
      markdown,
      labelledBy: labelId,
      placeholder,
      isCompact,
      onChange: (changed) => {
        notice = null;
        onChange(changed);
      },
      onPicture: (files) => {
        if (onFiles === undefined) return void (notice = pictureRefusal);
        notice = null;
        onFiles(files);
      },
      onOpenLink,
      onActiveActions: (active) => (activeActions = active),
      onAskLink: () => run("link"),
      onActiveBlock: (label) => (activeBlock = label),
      mentions:
        mentionAgents === undefined
          ? undefined
          : {
              onQuery: followQuery,
              onKey: takeMentionKey,
              isKnown: (agentId) =>
                mentionIds.includes(agentId) ||
                (mentionAgents ?? []).some((agent) => agent.id === agentId),
            },
    };
    void import("../services/markdown-editor")
      .then((module) => module.createMarkdownEditor(options))
      .then((created) => {
        const hasPersonMovedOn = endFocusWatch();
        if (isDestroyed) return created.destroy();
        editor = created;
        created.setFieldState(current.fieldState);
        created.setEditable(!current.isReadOnly);
        if (isFocusedOnOpen && !hasPersonMovedOn) created.focus();
      })
      .catch(() => (notice = EDITOR_FAILURE))
      .finally(endFocusWatch);
    return {
      update(next: Live) {
        current = next;
        editor?.setFieldState(next.fieldState);
        editor?.setEditable(!next.isReadOnly);
      },
      destroy() {
        isDestroyed = true;
        void editor?.destroy();
      },
    };
  }
</script>

<div class="flex flex-col gap-1">
  <EditorToolbar
    active={activeActions}
    isDisabled={editor === null || isReadOnly}
    onrun={run}
  />
  {#if isAskingLink}
    <LinkAddressField onadd={addLink} oncancel={cancelLink} />
  {/if}
  <div use:mountEditor={{ fieldState, isReadOnly }}></div>
  {#if offeredAgents.length > 0}
    <MentionList
      id={mentionListId}
      agents={offeredAgents}
      activeIndex={activeAgentIndex}
      {optionId}
      onchoose={mention}
    />
  {/if}
  <span aria-live="polite" class="sr-only" data-part="active-choice"
    >{announcement}</span
  >
</div>
{#if notice !== null}
  <p role="alert" class="text-ui text-bad">{notice}</p>
{/if}
