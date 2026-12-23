<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import SecretPlaceholderNote from "$shared/ui/secret-placeholder-note.svelte";
  import SwitchField from "$shared/ui/switch-field.svelte";
  import {
    restoreOffReason,
    systemPromptCountText,
    systemPromptProblem,
    systemPromptSourceText,
    systemPromptSpokenCount,
  } from "../models/system-prompt";
  import {
    confirmationText,
    type Confirmation,
  } from "../services/confirmations";
  import type {
    FailureText,
    SystemPromptRead,
  } from "../state/office-controller";
  import ConfirmDialog from "./confirm-dialog.svelte";

  interface Props {
    agentName: string;
    /** The role in words, for example "team lead"; it picks the default text. */
    role: string;
    /** Null until the first read is asked for. */
    prompt: SystemPromptRead | null;
    onload: () => void;
    /** Each answers the reason of a refusal, or null when it was kept. */
    onsave: (text: string) => Promise<FailureText>;
    onrestore: () => Promise<FailureText>;
    onsetexpertmode: (isOn: boolean) => Promise<FailureText>;
    /** True while the text differs from the one in use. */
    isDirty?: boolean;
  }

  let {
    agentName,
    role,
    prompt,
    onload,
    onsave,
    onrestore,
    onsetexpertmode,
    isDirty = $bindable(false),
  }: Props = $props();

  type SystemPromptConfirmation = Extract<
    Confirmation,
    { kind: "expert_mode_on" | "restore_system_prompt" }
  >;

  const HEADING_ID = "system-prompt-heading";
  const FIELD_ID = "system-prompt-text";
  const SOURCE_ID = "system-prompt-source";
  const COUNT_ID = "system-prompt-count";
  const RULE_ID = "system-prompt-rule";
  const EXPERT_STATE_ID = "system-prompt-expert-state";
  const EXPERT_HINT_ID = "system-prompt-expert-hint";
  const RESTORE_REASON_ID = "system-prompt-restore-reason";
  const LOADING_TEXT = "Loading the system prompt";
  const UNREADABLE_LEAD = "The system prompt could not be read.";
  const FAILED_LEADS = {
    save: "The system prompt was not saved.",
    restore: "The default text was not restored.",
    expertMode: "Expert mode was not changed.",
  };
  const RULE_LEAD = "The system prompt cannot be saved.";
  const EXPERT_HINT = "Turn on Expert mode to edit this text";

  /** The edited text; null while the person changed nothing. */
  let draft = $state<string | null>(null);
  let failure = $state<{
    change: keyof typeof FAILED_LEADS;
    message: string;
  } | null>(null);
  let confirmation = $state<SystemPromptConfirmation | null>(null);
  let field = $state<HTMLTextAreaElement | null>(null);

  const view = $derived(prompt?.view ?? null);
  const isExpertMode = $derived(view?.is_expert_mode === true);
  const editedText = $derived(draft ?? view?.text ?? "");
  // Also while the text is read-only or not read: the draft waits then, and
  // the person is asked before it is lost.
  const hasChanges = $derived(draft !== null && draft !== view?.text);
  const problem = $derived(
    isExpertMode && hasChanges ? systemPromptProblem(editedText) : null,
  );
  const restoreReason = $derived(view === null ? null : restoreOffReason(view));
  const failureLead = $derived(
    failure === null ? "" : FAILED_LEADS[failure.change],
  );
  const describedBy = $derived(
    [
      SOURCE_ID,
      isExpertMode ? COUNT_ID : null,
      problem === null ? null : RULE_ID,
    ]
      .filter((id) => id !== null)
      .join(" "),
  );

  $effect(() => {
    isDirty = hasChanges;
  });

  // The role picks the default text, so a new role reads it again.
  $effect(() => {
    void role;
    untrack(onload);
  });

  /** Runs one change; true when the office kept it. */
  async function send(
    change: keyof typeof FAILED_LEADS,
    request: () => Promise<FailureText>,
  ): Promise<boolean> {
    failure = null;
    const message = await request();
    if (message !== null) failure = { change, message };
    return message === null;
  }

  async function save(): Promise<void> {
    const sent = editedText;
    const isKept = await send("save", () => onsave(sent));
    // What the person typed while the save ran stays in the field.
    if (!isKept || draft !== sent) return;
    draft = null;
    // Save turns off now, and a control that turns off loses the focus.
    field?.focus();
  }

  function cancelEdit(): void {
    draft = null;
    failure = null;
    field?.focus();
  }

  /** The switch follows the saved state, so the click itself never turns it. */
  function askForExpertMode(event: MouseEvent): void {
    event.preventDefault();
    if (!isExpertMode) {
      confirmation = { kind: "expert_mode_on" };
      return;
    }
    // The browser puts the state from before the click back once this event
    // ends, which would undo an answer that comes sooner.
    setTimeout(() => {
      void send("expertMode", () => onsetexpertmode(false));
    });
  }

  async function confirm(): Promise<void> {
    if (confirmation === null) return;
    const { kind } = confirmation;
    confirmation = null;
    const isKept =
      kind === "expert_mode_on"
        ? await send("expertMode", () => onsetexpertmode(true))
        : await restore();
    if (!isKept) return;
    // The person goes on in the text: to edit it, or to read what came back.
    await tick();
    field?.focus();
  }

  async function restore(): Promise<boolean> {
    const isKept = await send("restore", onrestore);
    if (isKept) draft = null;
    return isKept;
  }
</script>

<!-- The hidden texts are placed against this section, so they scroll with it
  and never make the window itself scroll. -->
<section aria-labelledby={HEADING_ID} class="relative flex flex-col gap-2">
  <h3 id={HEADING_ID} class="text-[13px] font-semibold text-fg">
    System prompt
  </h3>
  {#if prompt?.phase === "failed"}
    <FailureMessage lead={UNREADABLE_LEAD} message={prompt.failure ?? ""} />
    <div>
      <Button size="compact" variant="secondary" onclick={onload}>Retry</Button>
    </div>
  {/if}
  {#if view === null}
    {#if prompt?.phase !== "failed"}
      <p role="status" class="text-ui text-mut">{LOADING_TEXT}</p>
    {/if}
  {:else}
    <p id={SOURCE_ID} class="text-ui text-fg">{systemPromptSourceText(view)}</p>
    <label for={FIELD_ID} class="sr-only">System prompt</label>
    <!-- Read-only with a disabled state, not the disabled attribute: a
      disabled field takes no focus, so a long text could not be scrolled or
      read with the keyboard. -->
    <textarea
      bind:this={field}
      id={FIELD_ID}
      aria-describedby={describedBy}
      aria-disabled={isExpertMode ? undefined : "true"}
      aria-invalid={problem === null ? undefined : "true"}
      readonly={!isExpertMode}
      rows="12"
      value={isExpertMode ? editedText : view.text}
      oninput={(event) => (draft = event.currentTarget.value)}
      class={[
        FIELD_CLASS,
        "w-full resize-y whitespace-pre-wrap",
        !isExpertMode && "bg-s2",
      ]}></textarea>
    <SecretPlaceholderNote text={isExpertMode ? editedText : view.text} />
    {#if isExpertMode}
      <p id={COUNT_ID} class="text-xs text-mut">
        {systemPromptCountText(editedText)}
      </p>
      <p role="status" class="sr-only">{systemPromptSpokenCount(editedText)}</p>
      {#if problem !== null}
        <FailureMessage
          id={RULE_ID}
          lead={RULE_LEAD}
          message={problem}
          isReportable={false}
        />
      {/if}
      <div class="flex flex-wrap gap-2">
        <Button
          size="compact"
          disabled={!hasChanges || problem !== null}
          onclick={() => void save()}
        >
          Save<span class="sr-only"> system prompt</span>
        </Button>
        <Button
          size="compact"
          variant="secondary"
          disabled={!hasChanges}
          onclick={cancelEdit}
        >
          Cancel
        </Button>
      </div>
    {/if}
    {#if failure !== null}
      <FailureMessage lead={failureLead} message={failure.message} />
    {/if}
    <SwitchField
      label="Expert mode"
      checked={isExpertMode}
      describedby={isExpertMode
        ? EXPERT_STATE_ID
        : `${EXPERT_STATE_ID} ${EXPERT_HINT_ID}`}
      onclick={askForExpertMode}
    />
    <p id={EXPERT_STATE_ID} class="text-ui text-fg">
      Expert mode is {isExpertMode ? "on" : "off"}
    </p>
    {#if !isExpertMode}
      <p id={EXPERT_HINT_ID} class="text-ui text-mut">{EXPERT_HINT}</p>
    {/if}
    <div class="flex flex-wrap items-center gap-2">
      <Button
        size="compact"
        variant="secondary"
        disabled={restoreReason !== null}
        describedby={restoreReason === null ? undefined : RESTORE_REASON_ID}
        onclick={() => (confirmation = { kind: "restore_system_prompt", role })}
      >
        Restore default
      </Button>
      {#if restoreReason !== null}
        <span id={RESTORE_REASON_ID} class="text-xs text-mut">
          {restoreReason}
        </span>
      {/if}
    </div>
  {/if}
</section>

{#if confirmation !== null}
  <ConfirmDialog
    text={confirmationText(confirmation, agentName)}
    onconfirm={() => void confirm()}
    oncancel={() => (confirmation = null)}
  />
{/if}
