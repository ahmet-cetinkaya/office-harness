<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import {
    KEEP_WORKTREES,
    changeStateText,
    removeChoice,
    worktreesWithChanges,
    type WorktreeChoice,
    type WorktreeStatus,
  } from "../models/worktree";

  interface Props {
    title: string;
    /** What the delete does to the agents, including a subtree count. */
    body: string;
    /** A line of its own under the text. */
    note?: string | null;
    statuses: WorktreeStatus[];
    onanswer: (choice: WorktreeChoice) => void;
    oncancel: () => void;
  }

  let {
    title,
    body,
    note = null,
    statuses,
    onanswer,
    oncancel,
  }: Props = $props();

  const withChanges = $derived(worktreesWithChanges(statuses));
  let isConfirmingRemoval = $state(false);
  // Keep is the default answer and takes the first focus; the second
  // question starts on Cancel, which keeps everything.
  let keepButton = $state<HTMLButtonElement | null>(null);
  let cancelButton = $state<HTMLButtonElement | null>(null);

  function remove(): void {
    if (withChanges.length === 0) onanswer(removeChoice(statuses));
    else isConfirmingRemoval = true;
  }
</script>

{#if isConfirmingRemoval}
  <Dialog
    title="Remove worktrees with changes?"
    onclose={oncancel}
    initialFocus={cancelButton}
  >
    <div role="alert" class="flex flex-col gap-2 text-mut">
      <p>Removing deletes these changes. They cannot be brought back.</p>
      <ul class="list-disc pl-5">
        {#each withChanges as status (status.agent_id)}
          <li>
            <strong>{status.name}</strong>: {changeStateText(status)}
          </li>
        {/each}
      </ul>
    </div>
    <DialogFooter>
      <Button variant="danger" onclick={() => onanswer(removeChoice(statuses))}>
        Remove worktrees and changes
      </Button>
      <Button
        variant="secondary"
        onclick={oncancel}
        bind:element={cancelButton}
      >
        Cancel and keep everything
      </Button>
    </DialogFooter>
  </Dialog>
{:else}
  <Dialog {title} onclose={oncancel} initialFocus={keepButton}>
    <p class="text-mut">{body} Press Escape to cancel.</p>
    {#if note !== null}
      <p class="text-fg">{note}</p>
    {/if}
    <ul class="list-disc pl-5 text-ui text-fg">
      {#each statuses as status (status.agent_id)}
        <li>
          <strong>{status.name}</strong>, branch {status.branch}:
          {changeStateText(status)}
        </li>
      {/each}
    </ul>
    <p class="text-ui text-mut">
      Files that git ignores are removed with the worktree.
    </p>
    <DialogFooter>
      <Button
        onclick={() => onanswer(KEEP_WORKTREES)}
        bind:element={keepButton}
      >
        Keep worktrees
      </Button>
      <Button variant="danger" onclick={remove}>Remove worktrees</Button>
      <Button variant="secondary" onclick={oncancel}>Cancel</Button>
    </DialogFooter>
  </Dialog>
{/if}
