<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { AgentTask } from "../models/agent";
  import { visibleText } from "../models/task-text";
  import type { FailureText } from "../state/office-controller";

  interface Props {
    task: AgentTask | null;
    /** The task id and name of the current task session, or null (0052). */
    label: string | null;
    isBusy: boolean;
    /** Saves the text; blank text clears the task. Answers a refusal, or null. */
    onsave: (text: string) => Promise<FailureText>;
  }

  const TASK_CHANGED_NOTICE =
    "The task changed while you were editing. Saving replaces the new text with yours.";

  let { task, label, isBusy, onsave }: Props = $props();

  let isEditing = $state(false);
  let draft = $state("");
  // The text the draft started from; a different text arriving while the
  // editor is open (a directive, or a clear) is the user's to know about.
  let openedText = $state<string | null>(null);
  // The server publishes the new task before it answers the save, so the
  // user's own text arrives while the editor is still open.
  let isSaving = $state(false);
  let failure = $state<FailureText>(null);
  let editor = $state<HTMLElement | null>(null);
  let editButton = $state<HTMLButtonElement | null>(null);

  // No maxlength on the field: it counts UTF-16 units, the server counts
  // Unicode scalar values, so the server's refusal is the one rule.
  const changedWhileEditing = $derived(
    isEditing && !isSaving && (task?.text ?? null) !== openedText,
  );

  async function startEditing(): Promise<void> {
    draft = task?.text ?? "";
    openedText = task?.text ?? null;
    failure = null;
    isEditing = true;
    await tick();
    editor?.querySelector("textarea")?.focus();
  }

  async function stopEditing(): Promise<void> {
    isEditing = false;
    await tick();
    editButton?.focus();
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    isSaving = true;
    try {
      failure = await onsave(draft);
    } finally {
      isSaving = false;
    }
    if (failure === null) await stopEditing();
  }

  async function clear(): Promise<void> {
    failure = await onsave("");
    // The Clear button leaves with the task, so focus goes to the button
    // that now reads "Set task" instead of falling to the page.
    if (failure === null) {
      await tick();
      editButton?.focus();
    }
  }
</script>

<section aria-labelledby="task-heading" class="flex flex-col gap-2">
  <h3 id="task-heading" class="text-[13px] font-semibold text-fg">Task</h3>
  {#if isEditing}
    <form bind:this={editor} class="flex flex-col gap-3" onsubmit={save}>
      <TextField
        label="Task text"
        hint="Shown in the agent's row. Nothing is typed into the terminal. Empty text clears the task."
        isMultiline
        bind:value={draft}
      />
      <p role="status" class="text-ui text-fg">
        {#if changedWhileEditing}{TASK_CHANGED_NOTICE}{/if}
      </p>
      <div class="flex flex-wrap gap-3">
        <Button size="compact" type="submit" disabled={isBusy}>Save task</Button
        >
        <Button size="compact" variant="secondary" onclick={stopEditing}
          >Cancel</Button
        >
      </div>
    </form>
  {:else}
    {#if label !== null}
      <p class="text-ui break-words font-semibold text-fg">{label}</p>
    {/if}
    {#if task === null}
      <p class="text-ui text-mut">No task text.</p>
    {:else}
      <p class="text-ui break-words whitespace-pre-wrap text-fg">
        {visibleText(task.text)}
      </p>
    {/if}
    <div class="flex flex-wrap gap-3">
      <Button
        size="compact"
        variant="secondary"
        bind:element={editButton}
        onclick={startEditing}
      >
        {task === null ? "Set task" : "Edit task"}
      </Button>
      {#if task !== null}
        <Button
          size="compact"
          variant="secondary"
          disabled={isBusy}
          onclick={clear}
        >
          Clear task
        </Button>
      {/if}
    </div>
  {/if}
  {#if failure !== null}
    <FailureMessage lead="The task was not saved." message={failure} />
  {/if}
</section>
