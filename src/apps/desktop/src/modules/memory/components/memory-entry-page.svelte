<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { formatTimestamp } from "$shared/utils";
  import type { MemoryScope } from "../models/memory-scope";
  import type { EntryContent, MemoryEntry } from "../models/memory-entry";
  import type { EntryEdit, TypedEntry } from "../models/typed-entry";
  import { authorText, flagText } from "../models/memory-text";
  import type { Decision } from "../services/memory-service";
  import type {
    ActionResult,
    EntryChanges,
  } from "../state/open-entry-controller";
  import DeleteEntryQuestion from "./delete-entry-question.svelte";
  import EntryLinks from "./entry-links.svelte";
  import LinkedText from "./linked-text.svelte";
  import MemoryForm from "./memory-form.svelte";
  import MemoryHistory from "./memory-history.svelte";
  import MemoryProposal from "./memory-proposal.svelte";
  import RejectedProposals from "./rejected-proposals.svelte";

  interface Props {
    entry: MemoryEntry;
    /** The entry was deleted elsewhere: only a form with typed text stays. */
    isGone: boolean;
    tab: EntryChanges;
    titleOf: (entryId: string) => string | null;
    /** Shows and speaks what a change did. */
    onresult: (text: string) => void;
    ondeleted: () => void;
    /** Opens a linked entry; without it links are plain words. */
    onopenentry?: (entryId: string) => void;
    /** The name of a memory, for the linked entries. */
    nameOfPlace?: (scope: MemoryScope) => string | null;
    /** What the person typed about the entry before the page showed again. */
    typed?: TypedEntry | null;
    /** The form holds text that is not saved, or no longer (null). */
    ontyped?: (typed: TypedEntry | null) => void;
  }

  let {
    entry,
    isGone,
    tab,
    titleOf,
    onresult,
    ondeleted,
    onopenentry,
    nameOfPlace = () => null,
    typed = null,
    ontyped,
  }: Props = $props();

  let editing = $state.raw<EntryEdit | null>(
    untrack(() => typed?.edit ?? null),
  );
  /** What the open delete question is about: the version that the person saw
   * when they asked, because the open entry can become newer. */
  let asked = $state.raw<MemoryEntry | null>(null);
  let isBusy = $state(false);
  let failure = $state<string | null>(null);
  let heading = $state<HTMLElement | null>(null);

  export function focusHeading(): void {
    heading?.focus();
  }

  const isActive = $derived(entry.state === "active");
  const isProposed = $derived(entry.state === "proposed");
  const wordText = $derived(
    entry.author.kind !== "person" && entry.has_person_word
      ? ", approved by you"
      : "",
  );

  // The pressed button can be gone after the change, so focus goes to the
  // heading, which stays.
  async function run(
    work: () => Promise<ActionResult>,
    done: string,
  ): Promise<void> {
    isBusy = true;
    const result = await work();
    isBusy = false;
    failure = result.kind === "done" ? null : result.message;
    if (result.kind === "done") onresult(done);
    await tick();
    focusHeading();
  }

  const decide = (itemId: string, decision: Decision, done: string) =>
    void run(() => tab.decide(itemId, entry.version, decision), done);

  const edit = (itemId: string | null, initial: EntryContent) =>
    (editing = { itemId, initial, seenVersion: entry.version });

  async function save(content: EntryContent): Promise<ActionResult> {
    const { itemId, seenVersion } = editing as EntryEdit;
    const result = await (itemId === null
      ? tab.edit({ entry_id: entry.entry_id, version: seenVersion }, content)
      : tab.decide(itemId, seenVersion, "approve_edited", content));
    if (result.kind === "refused" && result.isOutdated && editing !== null) {
      editing = { ...editing, seenVersion: entry.version };
    }
    return result;
  }

  async function endEditing(done: string | null): Promise<void> {
    editing = null;
    ontyped?.(null);
    if (done !== null) onresult(done);
    await tick();
    focusHeading();
  }
</script>

{#if editing !== null}
  <MemoryForm
    heading={editing.itemId === null ? "Edit the entry" : "Edit then approve"}
    initial={editing.initial}
    current={entry}
    saveLabel={editing.itemId === null ? "Save" : "Approve"}
    {save}
    typed={typed?.content}
    ontyped={(content) =>
      ontyped?.(content === null ? null : { content, edit: editing })}
    onsaved={() => void endEditing("The entry was saved.")}
    oncancel={() => void endEditing(null)}
  />
{:else if !isGone}
  <article aria-labelledby="memory-entry-heading" class="flex flex-col gap-3">
    <h3
      bind:this={heading}
      id="memory-entry-heading"
      tabindex="-1"
      class="[overflow-wrap:anywhere] text-[15px] font-semibold text-fg"
    >
      {entry.title}
    </h3>
    <p class="text-mut">
      {entry.kind}, {entry.state}{entry.is_pinned ? ", pinned" : ""}
    </p>
    <LinkedText text={entry.text} links={entry.links} {onopenentry} />
    <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1">
      <dt class="text-mut">Written</dt>
      <dd>
        {authorText(entry.author)}{wordText}, {formatTimestamp(
          entry.changed_at,
        )}
      </dd>
      <dt class="text-mut">Source</dt>
      <dd class="[overflow-wrap:anywhere] font-mono">
        {entry.source ?? "none"}
      </dd>
      <dt class="text-mut">Last read</dt>
      <dd>
        {entry.last_read_at === null
          ? "no agent read it yet"
          : formatTimestamp(entry.last_read_at)}
      </dd>
    </dl>
    {#each entry.flags as flag (`${flag.reason} ${flag.other_entry_id}`)}
      <p>Needs a look: {flagText(flag, titleOf)}</p>
    {/each}

    {#if failure !== null}
      <FailureMessage
        lead="Nothing was changed."
        message={failure}
        isReportable={false}
      />
    {/if}

    <div class="flex flex-wrap gap-2">
      {#if isProposed}
        <Button
          size="compact"
          disabled={isBusy}
          onclick={() =>
            decide(entry.entry_id, "approve", "The entry was approved.")}
        >
          Approve
        </Button>
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() => edit(entry.entry_id, entry)}
        >
          Edit then approve
        </Button>
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() =>
            decide(entry.entry_id, "reject", "The entry was rejected.")}
        >
          Reject
        </Button>
      {:else if isActive}
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() =>
            void run(
              () => tab.confirm(entry),
              "The entry is confirmed as still right.",
            )}
        >
          Confirm
        </Button>
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() => edit(null, entry)}
        >
          Edit
        </Button>
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() =>
            void run(
              () => tab.pin(entry, !entry.is_pinned),
              entry.is_pinned
                ? "The entry is not pinned any more."
                : "The entry was pinned.",
            )}
        >
          {entry.is_pinned ? "Unpin" : "Pin"}
        </Button>
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() =>
            void run(() => tab.archive(entry), "The entry was archived.")}
        >
          Archive
        </Button>
      {:else}
        <Button
          variant="secondary"
          size="compact"
          disabled={isBusy}
          onclick={() =>
            void run(() => tab.restore(entry), "The entry is active again.")}
        >
          Restore
        </Button>
      {/if}
      <Button
        variant="outline-danger"
        size="compact"
        disabled={isBusy}
        onclick={() => (asked = entry)}
      >
        Delete permanently
      </Button>
    </div>

    {#if onopenentry !== undefined}
      <EntryLinks {entry} {onopenentry} {nameOfPlace} />
    {/if}
    {#each entry.waiting as proposal (proposal.item_id)}
      <MemoryProposal
        {entry}
        {proposal}
        {isBusy}
        onapprove={() =>
          decide(
            proposal.item_id,
            "approve",
            proposal.action === "removal"
              ? "The entry was archived."
              : "The change was approved.",
          )}
        onreject={() =>
          decide(proposal.item_id, "reject", "The proposal was rejected.")}
        onedit={() => edit(proposal.item_id, proposal)}
      />
    {/each}
    {#if entry.rejected.length > 0}
      <RejectedProposals proposals={entry.rejected} />
    {/if}
    <MemoryHistory versions={entry.versions} />
  </article>
{/if}

{#if asked !== null}
  {@const entryAsked = asked}
  <DeleteEntryQuestion
    entryTitle={entryAsked.title}
    remove={() => tab.remove(entryAsked)}
    {ondeleted}
    oncancel={() => (asked = null)}
  />
{/if}
