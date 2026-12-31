<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import {
    DELETE_OFF_REASON,
    grantStatus,
    LOCKED_RESET_NOTE,
    lockedHelp,
    lockedResetWarning,
    MAX_SECRETS,
    resetQuestion,
    lastChangeText,
    lastReadText,
    storeLine,
    type Custody,
    type Secret,
  } from "../models/secrets";
  import {
    INITIAL_SECRETS,
    type SecretsController,
    type SecretsSnapshot,
  } from "../state/secrets-controller";

  interface Props {
    controller: SecretsController;
    /** The agents that a grant can name. */
    agents: { id: string; name: string }[];
    /** Speaks a text through the window's one live region. */
    onannounce: (text: string) => void;
  }

  let { controller, agents, onannounce }: Props = $props();

  type OpenedDialog =
    | { kind: "add" }
    | { kind: "reset" }
    | { kind: "replace" | "grant" | "delete"; name: string };

  const HEADING_ID = "secrets-heading";
  const ERROR_ID = "secrets-error";
  const DELETE_REASON_ID = "secrets-delete-reason";
  const SUMMARY =
    "Keys that an agent reads through a grant. A saved value is never shown again. Never put a secret in a command-line argument.";

  let snapshot = $state<SecretsSnapshot>(INITIAL_SECRETS);
  let failure = $state<string | null>(null);
  /** The dialog that shows, with the secret it acts on (0049). */
  let opened = $state<OpenedDialog | null>(null);
  let newName = $state("");
  /** The typed value of the add or the replace dialog. */
  let typedValue = $state("");
  /** The agent picked in the grant dialog. */
  let pickedAgentId = $state("");
  /** What the last reset said about the key it left, or null. */
  let resetNote = $state<string | null>(null);
  let isBusy = $state(false);
  // Cancel takes the first focus of a question, so a stray Enter does not
  // delete or reset.
  let cancelButton = $state<HTMLButtonElement | null>(null);
  let addButton = $state<HTMLButtonElement | null>(null);
  let resetButton = $state<HTMLButtonElement | null>(null);
  // A delete or the last grant removes the opener only when the list is read
  // again, which can land after the dialog closed (not reactive on purpose).
  let isOpenerCheckPending = false;

  const view = $derived(snapshot.view);
  const isLocked = $derived(view.store.kind === "locked");
  // A reset whose key could not be removed leaves the store ready with no
  // secret, and the key still kept. The reset can be repeated from there.
  const isKeyKept = $derived(
    snapshot.isLoaded &&
      view.store.kind === "ready" &&
      view.secrets.length === 0,
  );
  const openedSecret = $derived.by(() => {
    if (opened === null || !("name" in opened)) return null;
    const { name } = opened;
    return view.secrets.find((secret) => secret.name === name) ?? null;
  });
  const nameOfAgent = (agentId: string): string =>
    agents.find((agent) => agent.id === agentId)?.name ?? "deleted agent";

  $effect(() => {
    void view.secrets;
    if (!isOpenerCheckPending) return;
    isOpenerCheckPending = false;
    focusWhenOpenerIsGone();
  });

  onMount(() => {
    const unsubscribe = controller.subscribe((next) => (snapshot = next));
    void controller.load();
    return unsubscribe;
  });

  // A typed value never outlives the view (FR-018).
  onDestroy(() => (typedValue = ""));

  function open(dialog: OpenedDialog): void {
    failure = null;
    resetNote = null;
    typedValue = "";
    isOpenerCheckPending = false;
    if (dialog.kind === "add") newName = "";
    if (dialog.kind === "grant") {
      const secret = view.secrets.find((item) => item.name === dialog.name);
      pickedAgentId =
        secret === undefined ? "" : (ungranted(secret)[0]?.value ?? "");
    }
    opened = dialog;
  }

  // A cancel or a close empties the value field, as a save does (FR-018).
  function close(): void {
    opened = null;
    typedValue = "";
    failure = null;
  }

  async function act(work: () => Promise<string | null>): Promise<boolean> {
    isBusy = true;
    resetNote = null;
    failure = await work();
    isBusy = false;
    return failure === null;
  }

  /** Runs the work of a dialog, which closes when the work is done. */
  async function actInDialog(
    work: () => Promise<string | null>,
  ): Promise<void> {
    const listBefore = view.secrets;
    if (!(await act(work))) return;
    opened = null;
    isOpenerCheckPending = view.secrets === listBefore;
    await tick();
    // The dialog gives focus back to its opener first; a delete or the last
    // grant removes that button, and focus would fall to the page.
    queueMicrotask(focusWhenOpenerIsGone);
  }

  function focusWhenOpenerIsGone(): void {
    const focused = document.activeElement;
    if (focused !== null && focused !== document.body) return;
    if (addButton !== null && !addButton.disabled) addButton.focus();
    else resetButton?.focus();
  }

  async function add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const name = newName;
    const value = typedValue;
    // The field is empty from the moment of the save, saved or refused.
    typedValue = "";
    await actInDialog(() => controller.save(name, value));
  }

  async function replace(event: SubmitEvent, name: string): Promise<void> {
    event.preventDefault();
    const value = typedValue;
    typedValue = "";
    await actInDialog(() => controller.save(name, value));
  }

  function grantCount(secret: Secret | null): string {
    const count = secret?.grants.length ?? 0;
    return count === 1 ? "1 grant" : `${count} grants`;
  }

  function ungranted(secret: Secret): { value: string; label: string }[] {
    const held = new Set(secret.grants.map((grant) => grant.agentId));
    return agents
      .filter((agent) => !held.has(agent.id))
      .map((agent) => ({ value: agent.id, label: agent.name }));
  }

  async function grant(event: SubmitEvent, name: string): Promise<void> {
    event.preventDefault();
    if (pickedAgentId === "") return;
    const agentId = pickedAgentId;
    await actInDialog(() => controller.grant(name, agentId));
  }

  async function reset(): Promise<void> {
    await actInDialog(async () => {
      const { failure: resetFailure, note } = await controller.reset(
        view.secrets.length,
      );
      resetNote = note;
      return resetFailure;
    });
    if (opened === null && resetNote !== null) onannounce(resetNote);
  }
</script>

{#snippet failureInPlace()}
  {#if failure !== null}
    <FailureMessage
      id={ERROR_ID}
      lead="The change was not made."
      message={failure}
    />
  {/if}
{/snippet}

<!-- The way back to the secrets comes before the reset that deletes them. -->
{#snippet lockedTexts(custody: Custody, reason: string)}
  {@const help = lockedHelp(custody, reason)}
  {#if help !== null}
    <p class="text-ui text-fg">{help}</p>
  {/if}
  <p class="text-ui text-fg">{lockedResetWarning(custody)}</p>
{/snippet}

<SettingsCard title="Secrets" headingId={HEADING_ID} summary={SUMMARY}>
  {#snippet details()}
    <p>
      A saved value is never shown again; replace it to change it. An agent
      reads a secret it holds a grant for, with
      <code>office-harnessd agent-call secret.get</code>, and must hand it to a
      tool through standard input or a file descriptor, for example
      <code>... --value-only | tool --password-stdin</code>. Never put it in an
      argument: a command line is stored and shown in the CLI's own transcript.
      The office replaces a stored value as a second line of defense.
    </p>
  {/snippet}
  <p role="status" class="text-ui font-medium text-fg">
    {#if !snapshot.isLoaded && snapshot.loadFailure === null}
      Loading the secrets.
    {:else}
      {storeLine(view.store)}
    {/if}
  </p>
  {#if resetNote !== null}
    <p class="text-ui text-fg">{resetNote}</p>
  {/if}
  {#if snapshot.loadFailure !== null}
    <FailureMessage
      lead="The secrets did not load."
      message={snapshot.loadFailure}
    />
  {/if}
  {#if isLocked || isKeyKept}
    <section aria-label="Reset the store" class="flex flex-col gap-2">
      {#if view.store.kind === "locked"}
        <p class="text-ui text-fg">
          Reads, saves, and deletes are refused while the store is locked.
        </p>
        {@render lockedTexts(view.store.custody, view.store.reason)}
      {:else}
        <p class="text-ui text-fg">
          No secret is saved, but the store may still keep its key. Reset the
          store to remove it; a new key is made at the next save.
        </p>
      {/if}
      <div>
        <Button
          variant="secondary"
          bind:element={resetButton}
          onclick={() => open({ kind: "reset" })}
        >
          Reset…
        </Button>
      </div>
    </section>
  {/if}

  {#if snapshot.isLoaded && view.secrets.length === 0}
    <p class="text-ui text-mut">
      No secret is saved. Use Add secret to give an agent a key.
    </p>
  {/if}

  {#if view.secrets.length > 0}
    <ul class="flex flex-col gap-3">
      {#each view.secrets as secret (secret.name)}
        <li>
          <section
            aria-label={secret.name}
            class="flex flex-col gap-2 rounded-md border border-hair p-3"
          >
            <h4 class="text-[13px] font-semibold text-fg">
              {secret.name}
              <span class="text-ui font-normal text-mut">
                version {secret.version}
              </span>
            </h4>
            <p class="text-ui text-mut">{lastChangeText(secret)}</p>
            {#if secret.isUnreadable}
              <p class="text-ui font-medium text-bad">
                This secret cannot be read. Replace its value.
              </p>
            {/if}
            {#if secret.grants.length === 0}
              <p class="text-ui text-mut">No agent holds a grant.</p>
            {:else}
              <ul class="flex flex-col gap-1">
                {#each secret.grants as held (held.agentId)}
                  <li class="flex flex-wrap items-center gap-2 text-ui">
                    <span class="font-medium text-fg">
                      {nameOfAgent(held.agentId)}
                    </span>
                    <span class="text-mut">
                      {grantStatus(secret, held)}
                    </span>
                    {#if lastReadText(held) !== null}
                      <span class="text-mut">{lastReadText(held)}</span>
                    {/if}
                    <Button
                      variant="secondary"
                      size="compact"
                      disabled={isBusy}
                      onclick={() =>
                        void act(() =>
                          controller.revoke(secret.name, held.agentId),
                        )}
                    >
                      Revoke<span class="sr-only">
                        {nameOfAgent(held.agentId)} from {secret.name}</span
                      >
                    </Button>
                  </li>
                {/each}
              </ul>
            {/if}
            <div class="flex flex-wrap gap-2">
              {#if ungranted(secret).length > 0}
                <Button
                  variant="secondary"
                  size="compact"
                  disabled={isBusy}
                  onclick={() => open({ kind: "grant", name: secret.name })}
                >
                  Grant<span class="sr-only"> {secret.name} to an agent</span>…
                </Button>
              {/if}
              <Button
                variant="secondary"
                size="compact"
                disabled={isLocked}
                onclick={() => open({ kind: "replace", name: secret.name })}
              >
                Replace value<span class="sr-only"> of {secret.name}</span>…
              </Button>
              <Button
                variant="secondary"
                size="compact"
                disabled={isLocked}
                describedby={isLocked
                  ? `${DELETE_REASON_ID}-${secret.name}`
                  : undefined}
                onclick={() => open({ kind: "delete", name: secret.name })}
              >
                Delete<span class="sr-only"> {secret.name}</span>…
              </Button>
              {#if isLocked}
                <span
                  id={`${DELETE_REASON_ID}-${secret.name}`}
                  class="text-xs text-mut"
                >
                  {DELETE_OFF_REASON}
                </span>
              {/if}
            </div>
          </section>
        </li>
      {/each}
    </ul>
  {/if}

  <div>
    <Button
      disabled={isLocked}
      bind:element={addButton}
      onclick={() => open({ kind: "add" })}
    >
      Add secret…
    </Button>
  </div>

  {#if opened === null}
    {@render failureInPlace()}
  {/if}
</SettingsCard>

{#if opened?.kind === "add"}
  <Dialog title="Add a secret" onclose={close}>
    <form class="flex flex-col gap-3" onsubmit={add}>
      <TextField
        label="Name"
        hint="Letters A to Z, digits, and underscore, for example OPENAI_API_KEY."
        bind:value={newName}
      />
      <TextField
        label="Value"
        hint={`At least 8 bytes. It is shown as dots and cleared when you save. At most ${MAX_SECRETS} secrets.`}
        isSecret
        errorId={failure === null ? undefined : ERROR_ID}
        bind:value={typedValue}
      />
      {@render failureInPlace()}
      <DialogFooter>
        <Button type="submit" disabled={isBusy || isLocked}>Save secret</Button>
        <Button variant="secondary" onclick={close}>Cancel</Button>
      </DialogFooter>
    </form>
  </Dialog>
{:else if opened?.kind === "replace"}
  {@const name = opened.name}
  <Dialog title={`Replace the value of ${name}`} onclose={close}>
    <form
      class="flex flex-col gap-3"
      onsubmit={(event) => void replace(event, name)}
    >
      <TextField
        label={`New value of ${name}`}
        hint="At least 8 bytes. It is shown as dots and cleared when you save."
        isSecret
        errorId={failure === null ? undefined : ERROR_ID}
        bind:value={typedValue}
      />
      {@render failureInPlace()}
      <DialogFooter>
        <Button type="submit" disabled={isBusy}>Save new value</Button>
        <Button variant="secondary" onclick={close}>Cancel</Button>
      </DialogFooter>
    </form>
  </Dialog>
{:else if opened?.kind === "grant"}
  {@const name = opened.name}
  <Dialog title={`Grant ${name} to an agent`} onclose={close}>
    <form
      class="flex flex-col gap-3"
      onsubmit={(event) => void grant(event, name)}
    >
      <SelectField
        label="Agent"
        options={openedSecret === null ? [] : ungranted(openedSecret)}
        bind:value={pickedAgentId}
      />
      {@render failureInPlace()}
      <DialogFooter>
        <Button type="submit" disabled={isBusy || pickedAgentId === ""}
          >Grant</Button
        >
        <Button variant="secondary" onclick={close}>Cancel</Button>
      </DialogFooter>
    </form>
  </Dialog>
{:else if opened?.kind === "delete"}
  {@const name = opened.name}
  <Dialog title={`Delete ${name}?`} onclose={close} initialFocus={cancelButton}>
    <p class="text-mut">
      This removes {name} and its {grantCount(openedSecret)}. Press Escape to
      cancel.
    </p>
    {@render failureInPlace()}
    <DialogFooter>
      <Button
        variant="danger"
        disabled={isBusy}
        onclick={() => void actInDialog(() => controller.remove(name))}
      >
        Delete {name}
      </Button>
      <Button variant="secondary" bind:element={cancelButton} onclick={close}>
        Cancel
      </Button>
    </DialogFooter>
  </Dialog>
{:else if opened?.kind === "reset"}
  <Dialog title="Reset the store?" onclose={close} initialFocus={cancelButton}>
    <p class="text-mut">
      {resetQuestion(view.secrets.length)} Press Escape to cancel.
    </p>
    {#if view.store.kind === "locked"}
      {@render lockedTexts(view.store.custody, view.store.reason)}
      <p class="text-ui text-fg">{LOCKED_RESET_NOTE}</p>
    {/if}
    {@render failureInPlace()}
    <DialogFooter>
      <Button variant="danger" disabled={isBusy} onclick={() => void reset()}>
        Reset the store
      </Button>
      <Button variant="secondary" bind:element={cancelButton} onclick={close}>
        Cancel
      </Button>
    </DialogFooter>
  </Dialog>
{/if}
